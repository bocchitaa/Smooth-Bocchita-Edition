//! Bob, the voice assistant: a click on the bar is passed on to him.
//!
//! He is an extra. Nothing else needs him, and without him on this computer nothing of him is shown.
//!
//! While he runs he listens on a port of this computer only. If nobody answers there, he is started.
//! Whoever asks to watch is told what he is doing, a line for each change, until one of the two hangs up.
use crate::{util, Post};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use std::time::Duration;
use windows::Win32::System::Registry::HKEY_CURRENT_USER;

const PORT: u16 = 47622;
const PICTURE: &[u8] = include_bytes!("bob.png");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    Heard,
    Started,
    /// He has never run on this computer, as far as we know.
    Missing,
}

/// What he is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    #[default]
    Off,
    /// He is not on this computer.
    Missing,
    /// Older ones do not say more than that they are there.
    Running,
    Loading,
    Ready,
    Listening,
    Talking,
    /// He runs, but something went wrong.
    Stopped,
}
impl State {
    pub(crate) fn from(word: &str) -> State {
        match word {
            "loading" => State::Loading,
            "idle" => State::Ready,
            "listening" => State::Listening,
            "talking" => State::Talking,
            "off" => State::Stopped,
            _ => State::Running,
        }
    }
}

/// A line from him: what he does, or something to read that he does not say aloud.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum News {
    State(State),
    Says(String),
}
impl News {
    fn from(line: &str) -> News {
        match line.strip_prefix("say ") {
            Some(t) => News::Says(t.trim().to_string()),
            None => News::State(State::from(line)),
        }
    }
}

/// His picture for the bar, as a file, because pictures are loaded from files.
pub fn picture() -> String {
    let p = util::data_dir().join("bob-1.png");
    if !p.exists() {
        let _ = smooth_core::store::write_atomic(&p, PICTURE);
    }
    p.to_string_lossy().into_owned()
}

/// The program and what comes after it, from a command line like `"C:\\a b\\x.exe" "C:\\y.pyw"`.
fn parts(line: &str) -> Option<(String, String)> {
    let line = line.trim();
    let (program, rest) = match line.strip_prefix('"') {
        Some(l) => l.split_once('"')?,
        None => line.split_once(' ').unwrap_or((line, "")),
    };
    (!program.is_empty()).then(|| (program.to_string(), rest.trim().to_string()))
}

/// Bob writes down where he is each time he starts. Older ones are only known if they start with Windows.
fn command() -> Option<(String, String)> {
    let note = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("BOB").join("where.txt");
    let noted = std::fs::read_to_string(note).ok();
    let run = util::reg_text(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run", "BOB");
    noted.into_iter().chain(run).filter_map(|l| parts(&l)).find(|(p, _)| std::path::Path::new(p).is_file())
}

fn knock(port: u16, word: &str) -> Option<TcpStream> {
    let wait = Duration::from_millis(400);
    let mut s = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], port)), wait).ok()?;
    let _ = (s.set_read_timeout(Some(wait)), s.set_write_timeout(Some(wait)));
    s.write_all(format!("{word}\n").as_bytes()).ok()?;
    Some(s)
}
/// Whether any program of this computer waits for calls on this port.
fn listening(port: u16) -> bool {
    use windows::Win32::NetworkManagement::IpHelper::*;
    /// AF_INET, addresses such as 127.0.0.1
    const PLAIN: u32 = 2;
    unsafe {
        let mut size = 0;
        GetExtendedTcpTable(None, &mut size, false, PLAIN, TCP_TABLE_BASIC_LISTENER, 0);
        // A little more room, in case somebody joins in between.
        let mut table = vec![0u32; size as usize / 4 + 32];
        size = table.len() as u32 * 4;
        if GetExtendedTcpTable(Some(table.as_mut_ptr() as _), &mut size, false, PLAIN, TCP_TABLE_BASIC_LISTENER, 0) != 0 {
            // Not known, so knocking has to tell.
            return true;
        }
        let t = table.as_ptr() as *const MIB_TCPTABLE;
        let rows = std::slice::from_raw_parts((&raw const (*t).table).cast::<MIB_TCPROW_LH>(), (*t).dwNumEntries as usize);
        rows.iter().any(|r| u16::from_be(r.dwLocalPort as u16) == port)
    }
}
fn ask(word: &str) -> bool {
    let Some(mut s) = knock(PORT, word) else { return false };
    let mut answer = [0u8; 3];
    s.read_exact(&mut answer).is_ok() && &answer == b"bob"
}

/// Open his window, or start him. Takes a moment, so not on the thread of the interface.
pub fn visit() -> Said {
    if settings() {
        return Said::Heard;
    }
    start()
}
/// Tell him to listen, or start him. Takes a moment, so not on the thread of the interface.
pub fn call() -> Said {
    if ask("talk") {
        return Said::Heard;
    }
    start()
}
/// Start him, unless he is there already.
pub fn start() -> Said {
    // An older one hangs up on this word, but whoever opens the door is there.
    if knock(PORT, "here").is_some() {
        return Said::Heard;
    }
    // Quiet: no window of his own while he wakes up, and none if somebody else was quicker to start him.
    match command() {
        Some((program, args)) if util::run(&program, format!("{args} --quiet").trim(), false) => Said::Started,
        _ => Said::Missing,
    }
}
/// Ask him to leave.
pub fn stop() -> bool {
    ask("bye")
}
/// His own settings window.
pub fn settings() -> bool {
    ask("show")
}
/// Whether he has ever run here, so that he can be started.
pub fn known() -> bool {
    command().is_some()
}

/// Tell what he is doing from now on. While `on_bar`, his own round button is not needed, and he hides it.
pub fn watch(on_bar: Arc<AtomicBool>, tell: Post<News>) {
    util::thread("bob's state", move || {
        let mut last = None;
        let mut news = |n: News| match n {
            News::State(s) if last.replace(s) == Some(s) => {}
            n => tell(n),
        };
        loop {
            if !known() {
                // Only a look at a small file now and then, in case he is installed later.
                news(News::State(State::Missing));
                std::thread::sleep(Duration::from_secs(5));
                continue;
            }
            let shown = on_bar.load(SeqCst);
            // Knocking where nobody is takes Windows several tries, so first a look whether somebody listens.
            match listening(PORT).then(|| knock(PORT, if shown { "watch bar" } else { "watch" })).flatten() {
                Some(s) => follow(s, || on_bar.load(SeqCst) == shown, &mut news),
                None => news(News::State(State::Off)),
            }
            std::thread::sleep(Duration::from_millis(1500));
        }
    });
}
/// Read his lines until he hangs up or `go_on` says no.
fn follow(mut s: TcpStream, go_on: impl Fn() -> bool, news: &mut impl FnMut(News)) {
    let (mut line, mut buf, mut greeted) = (Vec::new(), [0u8; 64], false);
    while go_on() {
        match s.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                for b in &buf[..n] {
                    if *b != b'\n' {
                        // What he says is short. Anything longer is cut off.
                        if line.len() < 600 {
                            line.push(*b);
                        }
                        continue;
                    }
                    let word = String::from_utf8_lossy(&std::mem::take(&mut line)).trim().to_string();
                    if greeted {
                        news(News::from(&word));
                    } else if word == "bob" {
                        greeted = true;
                    } else {
                        return news(News::State(State::Off));
                    }
                }
            }
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(_) => break,
        }
    }
    if !greeted {
        news(News::State(State::Running));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn somebody_who_listens_is_noticed() {
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = door.local_addr().unwrap().port();
        assert!(listening(port));
        drop(door);
        assert!(!listening(port));
    }
    #[test]
    fn command_lines_come_apart() {
        let two = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(parts(r#""C:\a b\BOB.exe""#), two(r"C:\a b\BOB.exe", ""));
        assert_eq!(parts(r#""C:\py\pythonw.exe" "C:\my bob\start_bob.pyw""#), two(r"C:\py\pythonw.exe", r#""C:\my bob\start_bob.pyw""#));
        assert_eq!(parts(r"C:\BOB.exe"), two(r"C:\BOB.exe", ""));
        assert_eq!(parts("  "), None);
        assert_eq!(parts(r#""C:\Bob\BOB.exe" --quiet"#), two(r"C:\Bob\BOB.exe", "--quiet"));
    }

    /// Somebody at the other end who says this, in these pieces, and hangs up.
    fn heard(says: &'static [&'static str]) -> Vec<News> {
        let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = door.local_addr().unwrap().port();
        let other = std::thread::spawn(move || {
            let (mut s, _) = door.accept().unwrap();
            let mut asked = [0u8; 10];
            s.read_exact(&mut asked).unwrap();
            for part in says {
                s.write_all(part.as_bytes()).unwrap();
                std::thread::sleep(Duration::from_millis(30));
            }
            asked
        });
        let mut all = vec![];
        follow(knock(port, "watch bar").unwrap(), || true, &mut |s| all.push(s));
        assert_eq!(&other.join().unwrap(), b"watch bar\n");
        all
    }
    #[test]
    fn his_state_arrives_line_by_line() {
        use State::*;
        let states = |v: Vec<State>| v.into_iter().map(News::State).collect::<Vec<_>>();
        assert_eq!(heard(&["bob\nloading\n", "idle\nliste", "ning\ntalking\n", "off\n"]), states(vec![Loading, Ready, Listening, Talking, Stopped]));
        // Something to read comes between two states, in one piece.
        let mixed = heard(&["bob\nidle\nsay Volume ", "is at 80 percent.\nidle\n"]);
        assert_eq!(mixed, [News::State(Ready), News::Says("Volume is at 80 percent.".into()), News::State(Ready)]);
        // One from before hangs up without a word.
        assert_eq!(heard(&[]), states(vec![Running]));
        assert_eq!(heard(&["HTTP/1.1 400\n"]), states(vec![Off]));
    }
}
