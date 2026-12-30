//! Game mode: programs that only wait in the background close when a game starts, and come back after it.
//!
//! Everything without an open window counts, except what `STAY` lists, what belongs to a program that is open, what
//! makes a sound, and what does its work on a command line. They are asked to close, the way Windows asks before an
//! update, and may refuse. What was closed is written down first, so that it also comes back when Smooth itself was cut
//! off in between.
use crate::util::{data_dir, process_path, start_quietly};
use smooth_core::store;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::{BOOL, PWSTR};
use windows::Wdk::System::Threading::{NtQueryInformationProcess, PROCESSINFOCLASS};
use windows::Win32::Foundation::{CloseHandle, FILETIME, HANDLE, HWND, LPARAM, UNICODE_STRING, WPARAM};
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS, PROCESS_MEMORY_COUNTERS_EX2};
use windows::Win32::System::RestartManager::*;
use windows::Win32::System::Threading::*;
use windows::Win32::UI::WindowsAndMessaging::*;

/// Programs that look for new versions. Never in the middle of it, and nobody needs them back at once.
const UPDATERS: &[&str] = &["microsoftedgeupdate.exe", "googleupdate.exe", "braveupdate.exe", "adobearm.exe"];
/// These do not listen when asked, so they are ended. Without a window there is nothing in them to save: a browser that
/// waits for its next start, and small helpers of Windows.
const FORCE: &[&str] = &["msedge.exe", "crossdeviceservice.exe", "widgets.exe", "widgetservice.exe"];
/// Never closed: how the name of the program, or of a folder it is in, starts.
#[rustfmt::skip]
const STAY: &[&str] = &[
    // Bob, and parts that belong to other programs. For those of Windows' search see `Search`.
    "bob.exe", "msedgewebview2.exe",
    // Shops that run games, and what games need.
    "steam", "epicgames", "epicwebhelper", "epic games", "eadesktop", "ealauncher", "eabackground", "ea desktop", "origin", "ubisoft", "upc.exe", "uplay", "battle.net",
    "galaxy", "gog", "riot", "vgtray", "vgc", "easyanticheat", "beservice", "xbox", "gamingservices", "gamebar", "rockstar", "launcher.exe", "socialclub", "hyp.exe", "hyphelper",
    "hoyoplay", "exitlag", "wemod",
    // Protection, passwords and private networks.
    "msmpeng", "securityhealth", "windows defender", "malwarebytes", "mbam", "avast", "avg", "nortonsecurity", "norton", "mcafee", "eset", "kaspersky", "bdagent", "bitdefender",
    "bitwarden", "1password", "keepass", "nordvpn", "proton", "wireguard", "openvpn", "tailscale", "mullvad", "zerotier", "cloudflare", "clash", "v2ray",
    // Sound, graphics, fans, keyboards, mice and controllers.
    "nvidia", "nvcontainer", "amd", "radeon", "intel", "rtk", "realtek", "nahimic", "igfx", "dolby", "dts", "voicemeeter", "equalizer", "soundblaster", "sonic", "elgato",
    "logi", "lghub", "razer", "corsair", "icue", "steelseries", "hyperx", "roccat", "wooting", "asus", "armoury", "msi", "gigabyte", "nzxt", "lian", "signalrgb", "openrgb",
    "afterburner", "rtss", "rivatuner", "hwinfo", "fancontrol", "speedfan", "argus", "ds4windows", "rewasd", "x360ce", "autohotkey", "powertoys", "wacom",
    // Talking and recording.
    "discord", "teamspeak", "ts3client", "mumble", "obs64", "obs-studio", "streamlabs", "medal", "outplayed", "overwolf", "sharex",
    // Files on their way: a copy in the cloud or a download.
    "onedrive", "googledrivefs", "dropbox", "megasync", "nextcloud", "syncthing", "icloud", "idman", "internet download manager", "qbittorrent", "utorrent", "bittorrent",
    "transmission", "jdownloader", "free download manager",
    // Work that goes on by itself, help from afar, and help for the eyes.
    "claude", "docker", "wsl", "vmware", "virtualbox", "teamviewer", "anydesk", "parsec", "sunshine", "rustdesk", "nvda", "python", "java",
];

/// Only one of them at a time: closing takes a moment, and the game may be over before it is done.
static BUSY: Mutex<()> = Mutex::new(());

struct Process {
    pid: u32,
    parent: u32,
    /// The file name in small letters.
    name: String,
}

fn processes() -> Vec<Process> {
    let mut out = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more {
            out.push(Process { pid: e.th32ProcessID, parent: e.th32ParentProcessID, name: crate::util::text(&e.szExeFile).to_lowercase() });
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    out
}

/// May game mode close this program at all? `path` is the whole path.
fn allowed(path: &str) -> bool {
    let path = path.to_lowercase();
    let windows = std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into()).to_lowercase() + "\\";
    let name = path.rsplit('\\').next().unwrap_or("");
    // The drive says nothing, and neither does the name of the user.
    let parts = || path.split('\\').skip(if path.get(1..9) == Some(":\\users\\") { 3 } else { 1 });
    // Somebody is putting a program in place. Only the known ones are looked at more closely.
    let installs = ["update", "setup", "install"].iter().any(|w| name.contains(w)) && !UPDATERS.contains(&name);
    !path.is_empty() && !path.starts_with(&windows) && !name.starts_with("smooth") && !name.contains("vpn") && !installs && !parts().any(|p| STAY.iter().any(|k| p.starts_with(k)))
}

/// Does one of the two lie in the folder of the other? Such programs belong together.
fn related(a: &str, b: &str) -> bool {
    let within = |a: &str, b: &str| a.rfind('\\').is_some_and(|i| i > 2 && b.starts_with(&a[..=i]));
    within(a, b) || within(b, a)
}

/// Programs of the command line do some work for somebody, and could not be started again as they were.
fn command_line(path: &str) -> bool {
    use std::io::Read;
    let mut b = vec![];
    if std::fs::File::open(path).and_then(|f| f.take(4096).read_to_end(&mut b)).is_err() {
        return false;
    }
    let two = |at: usize| b.get(at..at + 2).map(|x| u16::from_le_bytes([x[0], x[1]]));
    // Where the header starts, and which kind of program it names there: 3 is the command line.
    two(0x3c).and_then(|at| two(at as usize + 92)) == Some(3)
}

/// A program that could close: its path, and its processes.
struct Idle {
    path: String,
    all: Vec<u32>,
    /// The first of them started the others, and they leave with it.
    first: Vec<u32>,
}

/// The processes with a window on another desktop of Windows. The bar leaves those out, but they are open.
fn elsewhere() -> Vec<u32> {
    unsafe extern "system" fn each(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let (mut hidden, mut pid) = (0u32, 0u32);
            let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut hidden as *mut _ as _, 4);
            if hidden == DWM_CLOAKED_SHELL && IsWindowVisible(h).as_bool() && GetWindowTextLengthW(h) > 0 {
                GetWindowThreadProcessId(h, Some(&mut pid));
                (*(l.0 as *mut Vec<u32>)).push(pid);
            }
        }
        true.into()
    }
    let mut pids: Vec<u32> = vec![];
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&mut pids as *mut _ as isize)) };
    pids
}

/// What only waits in the background. `open`: whole paths of the programs with a window. `keep`: file names.
fn idle(all: &[Process], open: &[String], keep: &[String]) -> Vec<Idle> {
    let paths: HashMap<u32, String> = all.iter().filter(|p| p.pid > 4).filter_map(|p| Some((p.pid, process_path(p.pid)?.to_lowercase()))).collect();
    let mut open: Vec<String> = open.iter().map(|p| p.to_lowercase()).collect();
    open.extend(elsewhere().iter().filter_map(|p| paths.get(p).cloned()));
    open.extend(crate::audio::in_use().iter().map(|p| p.to_lowercase()));
    // These two start nearly everything, so what they started is not a part of them.
    let starter = |p: &str| p.ends_with("\\explorer.exe") || p.rsplit('\\').next().is_some_and(|n| n.starts_with("smooth"));
    open.retain(|p| !p.is_empty() && !starter(p));
    let parents: HashMap<u32, u32> = all.iter().map(|p| (p.pid, p.parent)).collect();
    // A process and those that started it. The numbers may go round in a circle.
    let line = |pid: u32| std::iter::successors(Some(pid), |p| parents.get(p).copied().filter(|q| !paths.get(q).is_some_and(|x| starter(x)))).take(16);
    let is_open = |pid: &u32| paths.get(pid).is_some_and(|p| open.contains(p));
    let above: Vec<u32> = all.iter().filter(|p| is_open(&p.pid)).flat_map(|p| line(p.pid)).collect();

    let mut names: Vec<&String> = paths.values().collect();
    names.sort();
    names.dedup();
    let mut out = vec![];
    for path in names {
        let name = path.rsplit('\\').next().unwrap_or("");
        if !allowed(path) || keep.iter().any(|k| k.eq_ignore_ascii_case(name)) || open.iter().any(|o| related(o, path)) || command_line(path) {
            continue;
        }
        let own: Vec<&Process> = all.iter().filter(|p| paths.get(&p.pid) == Some(path)).collect();
        if own.iter().any(|p| above.contains(&p.pid) || line(p.pid).any(|a| is_open(&a))) {
            continue;
        }
        let first: Vec<u32> = own.iter().filter(|p| !own.iter().any(|q| q.pid == p.parent)).map(|p| p.pid).collect();
        // What belongs to Windows or to somebody else could not be closed anyway.
        if !first.is_empty() && first.iter().all(|p| ours(*p)) {
            out.push(Idle { path: path.clone(), all: own.iter().map(|p| p.pid).collect(), first });
        }
    }
    out
}

/// The command line a process was started with, without the program itself.
fn arguments(pid: u32) -> String {
    const COMMAND_LINE: PROCESSINFOCLASS = PROCESSINFOCLASS(60);
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return String::new() };
        // Aligned like the structure at its start; the text follows it.
        let mut b = vec![0u64; 8200];
        let ok = NtQueryInformationProcess(p, COMMAND_LINE, b.as_mut_ptr() as _, (b.len() * 8) as u32, &mut 0).is_ok();
        let _ = CloseHandle(p);
        let u = &*(b.as_ptr() as *const UNICODE_STRING);
        if !ok || u.Buffer.is_null() {
            return String::new();
        }
        after_program(&String::from_utf16_lossy(std::slice::from_raw_parts(u.Buffer.0, u.Length as usize / 2))).to_string()
    }
}
fn after_program(line: &str) -> &str {
    let line = line.trim();
    match line.strip_prefix('"') {
        Some(l) => l.split_once('"').map_or("", |x| x.1),
        None => line.split_once(' ').map_or("", |x| x.1),
    }
    .trim()
}

/// Windows' own search, and the web pages it keeps ready for itself (msedgewebview2). They take hundreds of megabytes,
/// and Windows starts both again at once when they are ended. So the search is paused, and only its pages are ended.
struct Search {
    pid: u32,
    path: String,
    pages: Vec<u32>,
}
/// How it is called in the list of what stays open.
const PAGES: &str = "msedgewebview2.exe";

fn search(all: &[Process], keep: &[String]) -> Option<Search> {
    if keep.iter().any(|k| k.eq_ignore_ascii_case(PAGES)) {
        return None;
    }
    let host = all.iter().find(|p| p.name == "searchhost.exe")?;
    let mut pages: Vec<u32> = all.iter().filter(|p| p.name == PAGES && p.parent == host.pid).map(|p| p.pid).collect();
    let parts: Vec<u32> = all.iter().filter(|p| p.name == PAGES && pages.contains(&p.parent)).map(|p| p.pid).collect();
    pages.extend(parts);
    let path = process_path(host.pid)?;
    (!pages.is_empty()).then_some(Search { pid: host.pid, path, pages })
}
#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtSuspendProcess(process: HANDLE) -> i32;
    fn NtResumeProcess(process: HANDLE) -> i32;
}
/// Stop a process where it is, or let it go on.
fn pause(pid: u32, on: bool) -> bool {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_SUSPEND_RESUME, false, pid) else { return false };
        let done = if on { NtSuspendProcess(p) } else { NtResumeProcess(p) } >= 0;
        let _ = CloseHandle(p);
        done
    }
}

/// Tell a program that it is about to end, as when Windows shuts down, so that it can leave its files in order.
fn warn(pid: u32) {
    unsafe extern "system" fn each(h: HWND, pid: LPARAM) -> BOOL {
        let mut owner = 0;
        unsafe {
            GetWindowThreadProcessId(h, Some(&mut owner));
            if owner as isize == pid.0 {
                let _ = PostMessageW(Some(h), WM_ENDSESSION, WPARAM(1), LPARAM(ENDSESSION_CLOSEAPP as isize));
            }
        }
        true.into()
    }
    let _ = unsafe { EnumWindows(Some(each), LPARAM(pid as isize)) };
}

/// Ask some processes of one program to close. Nothing is forced.
fn ask(pids: &[u32]) {
    unsafe {
        let mut list = vec![];
        for pid in pids {
            let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, *pid) else { continue };
            let (mut born, mut a, mut b, mut c) = <(FILETIME, FILETIME, FILETIME, FILETIME)>::default();
            if GetProcessTimes(p, &mut born, &mut a, &mut b, &mut c).is_ok() {
                list.push(RM_UNIQUE_PROCESS { dwProcessId: *pid, ProcessStartTime: born });
            }
            let _ = CloseHandle(p);
        }
        let (mut session, mut key) = (0u32, [0u16; CCH_RM_SESSION_KEY as usize + 1]);
        if list.is_empty() || RmStartSession(&mut session, None, PWSTR(key.as_mut_ptr())).is_err() {
            return;
        }
        if RmRegisterResources(session, None, Some(&list), None).is_ok() {
            let _ = RmShutdown(session, 0, None);
        }
        let _ = RmEndSession(session);
    }
}

fn note() -> PathBuf {
    data_dir().join("game-closed.json")
}

/// Close what only waits in the background, except the programs of `keep` (file names) and those with a window (`open`:
/// whole paths). Takes a moment. It happens once for a game, so whatever is opened later stays. Returns how much memory
/// they used.
pub fn stop(keep: &[String], open: &[String]) -> u64 {
    let _one = BUSY.lock();
    let mut closed: Vec<(String, String)> = store::load(&note());
    let all = processes();
    let mut list = idle(&all, open, keep);
    let updater = |i: &Idle| UPDATERS.contains(&i.path.rsplit('\\').next().unwrap_or(""));
    // An updater that has started something else is installing a new version.
    list.retain(|i| !updater(i) || !all.iter().any(|p| i.all.contains(&p.parent) && !i.all.contains(&p.pid)));
    for i in list.iter().filter(|i| !updater(i)) {
        if !closed.iter().any(|c| c.0 == i.path) {
            closed.push((i.path.clone(), arguments(i.first[0])));
        }
    }
    // Paused only once, or waking it once would not be enough. The number of its process takes the place of the arguments.
    let search = search(&all, keep).filter(|s| !closed.iter().any(|c| c.0 == s.path));
    if let Some(s) = &search {
        closed.push((s.path.clone(), s.pid.to_string()));
    }
    let _ = store::save(&note(), &closed);
    let mut freed = 0;
    if let Some(s) = search {
        if pause(s.pid, true) {
            freed = s.pages.iter().map(|p| memory(*p)).sum();
            for p in &s.pages {
                crate::wins::end(*p);
            }
        } else {
            closed.retain(|c| c.0 != s.path);
        }
    }
    // All at once: one that thinks about it must not hold up the others.
    let results: Vec<(String, u64)> = std::thread::scope(|s| {
        let each: Vec<_> = list.iter().map(|i| s.spawn(move || (i.path.clone(), close(i, updater(i))))).collect();
        each.into_iter().filter_map(|t| t.join().ok()).collect()
    });
    // Whoever refused is still there and need not be started again.
    closed.retain(|c| !results.iter().any(|r| r.0 == c.0 && r.1 == 0));
    let _ = store::save(&note(), &closed);
    freed + results.iter().map(|r| r.1).sum::<u64>()
}
/// Returns the memory it used, or 0 if it is still there.
fn close(i: &Idle, updater: bool) -> u64 {
    let used: u64 = i.all.iter().map(|p| memory(*p)).sum();
    if updater || FORCE.contains(&i.path.rsplit('\\').next().unwrap_or("")) {
        i.first.iter().for_each(|p| warn(*p));
        std::thread::sleep(Duration::from_millis(700));
        for p in i.first.iter().filter(|p| process_path(**p).is_some_and(|x| x.eq_ignore_ascii_case(&i.path))) {
            crate::wins::end(*p);
        }
    } else {
        ask(&i.first);
    }
    let until = Instant::now() + Duration::from_secs(3);
    while running(&i.path) && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(100));
    }
    if running(&i.path) {
        0
    } else {
        used.max(1)
    }
}

fn running(path: &str) -> bool {
    let name = path.rsplit('\\').next().unwrap_or("").to_lowercase();
    processes().iter().any(|p| p.name == name && process_path(p.pid).is_some_and(|x| x.eq_ignore_ascii_case(path)))
}

/// Start again what was closed. Does nothing if nothing was.
pub fn reopen() {
    let _one = BUSY.lock();
    start_again();
}
/// The same while Smooth is leaving. If programs are still being closed, the next start brings them back.
pub fn reopen_now() {
    if let Ok(_one) = BUSY.try_lock() {
        start_again();
    }
}
fn start_again() {
    let closed: Vec<(String, String)> = store::load(&note());
    let _ = std::fs::remove_file(note());
    for (path, args) in closed {
        if path.to_lowercase().ends_with("\\searchhost.exe") {
            // Only if it is still the same one: a new one is awake.
            if let Some(pid) = args.parse().ok().filter(|pid| runs(*pid, &path)) {
                pause(pid, false);
            }
            continue;
        }
        if let Some(program) = again(&path, &args) {
            if !running(&path) && std::fs::symlink_metadata(&program).is_ok() {
                start_quietly(&program, &args);
            }
        }
    }
}
/// How to start a program again. Those from the Store have a stand-in for it; the parts that Windows starts by itself
/// when they are needed are left to it.
fn again(path: &str, args: &str) -> Option<String> {
    if !path.to_lowercase().contains("\\windowsapps\\") {
        return Some(path.into());
    }
    if args.to_lowercase().contains("-embedding") {
        return None;
    }
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
    Some(base.join(r"Microsoft\WindowsApps").join(path.rsplit('\\').next()?).to_string_lossy().into_owned())
}
/// Is there something to bring back?
pub fn pending() -> bool {
    note().exists()
}

/// Whether the game of this process still runs. Numbers of processes are used again, so its path counts too.
pub fn runs(pid: u32, path: &str) -> bool {
    process_path(pid).is_some_and(|p| p.eq_ignore_ascii_case(path))
}

/// How long a process has been running.
pub fn age(pid: u32) -> Option<Duration> {
    unsafe {
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut born, mut a, mut b, mut c) = <(FILETIME, FILETIME, FILETIME, FILETIME)>::default();
        let told = GetProcessTimes(p, &mut born, &mut a, &mut b, &mut c).is_ok();
        let _ = CloseHandle(p);
        let now = windows::Win32::System::SystemInformation::GetSystemTimeAsFileTime();
        let steps = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
        // Windows counts in steps of 100 nanoseconds.
        told.then(|| Duration::from_nanos(steps(now).saturating_sub(steps(born)) * 100))
    }
}

/// What would close if a game started now, the biggest first: file name and memory.
pub fn background(open: &[String]) -> Vec<(String, u64)> {
    let all = processes();
    let name = |i: &Idle| process_path(i.first[0]).and_then(|p| Some(p.rsplit('\\').next()?.to_string())).unwrap_or_default();
    let mut v: Vec<_> = idle(&all, open, &[]).iter().map(|i| (name(i), i.all.iter().map(|p| memory(*p)).sum())).collect();
    if let Some(s) = search(&all, &[]) {
        v.push((PAGES.into(), s.pages.iter().map(|p| memory(*p)).sum()));
    }
    v.sort_by_key(|x: &(String, u64)| std::cmp::Reverse(x.1));
    v
}
fn ours(pid: u32) -> bool {
    unsafe { OpenProcess(PROCESS_TERMINATE, false, pid).map(|p| CloseHandle(p)).is_ok() }
}
/// The memory a process alone takes, as Task Manager shows it.
fn memory(pid: u32) -> u64 {
    unsafe {
        let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) else { return 0 };
        let mut c = PROCESS_MEMORY_COUNTERS_EX2::default();
        let new = GetProcessMemoryInfo(p, &mut c as *mut _ as *mut PROCESS_MEMORY_COUNTERS, size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32).is_ok();
        if !new {
            // Older ones of Windows know less.
            let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as *mut PROCESS_MEMORY_COUNTERS, size_of::<PROCESS_MEMORY_COUNTERS>() as u32);
            c.PrivateWorkingSetSize = c.PagefileUsage;
        }
        let _ = CloseHandle(p);
        c.PrivateWorkingSetSize as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_must_stay_is_never_closed() {
        for p in [
            r"C:\Windows\explorer.exe",
            r"C:\Program Files (x86)\Steam\steamwebhelper.exe",
            r"D:\Bob\BOB.exe",
            r"C:\Program Files\Malwarebytes\Malwarebytes.exe",
            r"C:\Program Files\AMD\CNext\CNext\cncmd.exe",
            r"C:\Users\me\AppData\Local\Discord\app-1\Discord.exe",
            r"D:\x\SuperVPN.exe",
            r"C:\Users\me\AppData\Local\Temp\setup-x.exe",
            "",
        ] {
            assert!(!allowed(p), "{p}");
        }
        for p in [r"D:\Wall\Wall.exe", r"C:\Users\Discordia\AppData\Local\Notes\notes.exe", r"C:\x\MicrosoftEdgeUpdate.exe", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"] {
            assert!(allowed(p), "{p}");
        }
    }
    #[test]
    fn what_belongs_to_an_open_program_stays() {
        assert!(related(r"c:\app\app.exe", r"c:\app\bin\helper.exe") && related(r"c:\app\bin\helper.exe", r"c:\app\app.exe"));
        assert!(!related(r"c:\app\app.exe", r"c:\apple\a.exe"));
        assert!(!related(r"c:\app.exe", r"c:\other\a.exe"), "the drive itself is not a folder they share");
    }
    #[test]
    fn programs_of_the_command_line_are_known() {
        assert!(command_line(r"C:\Windows\System32\cmd.exe"));
        assert!(!command_line(r"C:\Windows\explorer.exe") && !command_line(r"C:\nothing.exe"));
        // This test is one itself.
        let me = std::env::current_exe().unwrap().to_string_lossy().into_owned();
        assert!(!idle(&processes(), &[], &[]).iter().any(|i| i.path.eq_ignore_ascii_case(&me)));
    }
    #[test]
    fn a_command_line_without_its_program() {
        assert_eq!(after_program(r#""C:\a b\x.exe" --quiet "D:\y z""#), r#"--quiet "D:\y z""#);
        assert_eq!(after_program(r"C:\x.exe -a"), "-a");
        assert_eq!(after_program(r#""D:\LiteWall\LiteWall.exe" "#), "");
        assert!(arguments(std::process::id()).len() < 4000);
    }
    #[test]
    fn a_game_is_known_by_its_path_too() {
        let me = std::env::current_exe().unwrap().to_string_lossy().into_owned();
        assert!(runs(std::process::id(), &me));
        assert!(!runs(std::process::id(), r"C:\other.exe"));
        assert!(age(std::process::id()).unwrap() < Duration::from_secs(600));
    }
    #[test]
    fn what_windows_starts_itself_is_left_to_it() {
        assert_eq!(again(r"D:\a\b.exe", "-x").as_deref(), Some(r"D:\a\b.exe"));
        assert_eq!(again(r"C:\Program Files\WindowsApps\X\CrossDeviceService.exe", "-RegisterProcessAsComServer -Embedding"), None);
        assert!(again(r"C:\Program Files\WindowsApps\X\ms-teams.exe", "").unwrap().ends_with(r"\Microsoft\WindowsApps\ms-teams.exe"));
    }
    #[test]
    fn a_paused_process_goes_on() {
        let mut p = std::process::Command::new(r"C:\Windows\System32\cmd.exe").args(["/c", "ping -n 2 127.0.0.1 >nul"]).spawn().unwrap();
        assert!(pause(p.id(), true) && p.try_wait().unwrap().is_none());
        assert!(pause(p.id(), false) && p.wait().unwrap().success());
    }
    #[test]
    fn the_pages_of_the_search_are_found() {
        let one = |pid, parent, name: &str| Process { pid, parent, name: name.into() };
        // The number of this test stands for the search, so that it has a path.
        let me = std::process::id();
        let all = [one(me, 1, "searchhost.exe"), one(71, me, PAGES), one(72, 71, PAGES), one(73, 9, PAGES)];
        assert_eq!(search(&all, &[]).unwrap().pages, [71, 72], "those of other programs stay");
        assert!(search(&all, &["MSEdgeWebView2.exe".into()]).is_none() && search(&all[..1], &[]).is_none());
    }
    #[test]
    #[ignore = "looks at the programs of this computer"]
    fn what_would_close_here() {
        let open: Vec<String> = crate::wins::Lister::default().list().into_iter().map(|w| w.exe).collect();
        let names = |v: Vec<Idle>| v.into_iter().map(|i| i.path).collect::<Vec<_>>();
        println!("would close: {:#?}", names(idle(&processes(), &open, &["LiteWall.exe".into()])));
        println!("on another desktop: {:?}", elsewhere().iter().map(|p| process_path(*p)).collect::<Vec<_>>());
        println!("in use for sound: {:?}", crate::audio::in_use());
    }
}
