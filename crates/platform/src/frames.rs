//! How many pictures per second a game makes.
//!
//! Only the game's own ones: what else moves on the screen, like a live wallpaper or an overlay, does not count. Windows
//! notes in its own event trace each time a program hands over a picture (Direct3D 9 to 12), and here those of one
//! process are counted. Nothing is put into the game. What is not known is not guessed: then there is no number.
use crate::{traffic, util};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Security::*;
use windows::Win32::System::Diagnostics::Etw::*;
use windows::Win32::System::SystemInformation::GetSystemTimePreciseAsFileTime;

/// The process of the game, or 0.
static GAME: AtomicU32 = AtomicU32::new(0);
static RUNNING: AtomicBool = AtomicBool::new(false);
/// Below zero: not known.
static NOW: AtomicI32 = AtomicI32::new(-1);
/// Which window's row of pictures, and when, in tenths of a microsecond.
static MADE: Mutex<Vec<(u64, i64)>> = Mutex::new(vec![]);

const NAME: PCWSTR = w!("Smooth game pictures");
/// Microsoft-Windows-DXGI (Direct3D 10 to 12) and Microsoft-Windows-D3D9, with the event "a picture is handed over".
const DXGI: (GUID, u16) = (GUID::from_u128(0xca11c036_0102_4a2d_a6ad_f03cfed5d3c9), 42);
const D3D9: (GUID, u16) = (GUID::from_u128(0x783aca0a_790e_4d7f_8451_aa850511c6b9), 1);
const KINDS: u64 = 2;
const SECOND: i64 = 10_000_000;

/// Pictures per second, counted over the last second, or `None` while that is not known.
pub fn per_second() -> Option<u32> {
    u32::try_from(NOW.load(SeqCst)).ok()
}

/// Count the pictures of this process, or stop counting. Cheap to call again and again.
pub fn want(game: Option<u32>) {
    let pid = game.unwrap_or(0);
    if GAME.swap(pid, SeqCst) != pid && pid == 0 {
        // At once: a trace outlives the program that began it.
        control(EVENT_TRACE_CONTROL_STOP);
        NOW.store(-1, SeqCst);
    }
    if pid != 0 && !RUNNING.swap(true, SeqCst) {
        util::thread("frames", || loop {
            while let pid @ 1.. = GAME.load(SeqCst) {
                if let Ok(_listening) = Listener::open(pid) {
                    count(pid);
                }
                NOW.store(-1, SeqCst);
                // Not allowed, or somebody has ended the trace.
                let until = Instant::now() + Duration::from_secs(5);
                while GAME.load(SeqCst) == pid && Instant::now() < until {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
            RUNNING.store(false, SeqCst);
            // Wanted again in the moment between the two?
            if GAME.load(SeqCst) == 0 || RUNNING.swap(true, SeqCst) {
                return;
            }
        });
    }
}
fn count(pid: u32) {
    while GAME.load(SeqCst) == pid {
        std::thread::sleep(Duration::from_millis(250));
        // Windows would hand the events over once a second only.
        if !control(EVENT_TRACE_CONTROL_FLUSH) {
            return;
        }
        let n = MADE.lock().map(|mut m| {
            let last = m.iter().map(|p| p.1).max().unwrap_or(0);
            m.retain(|p| p.1 > last - SECOND);
            // They still arrive late, so the clock is no measure. Only when nothing comes any more.
            if now() - last < SECOND * 2 {
                rate(&m)
            } else {
                None
            }
        });
        if GAME.load(SeqCst) == pid {
            NOW.store(n.ok().flatten().map_or(-1, |n| n as i32), SeqCst);
        }
    }
}
/// From the time between the pictures. A game may have more than one window that gets some: the one with the most is
/// the game. Less than a quarter of a second is too short to tell.
fn rate(made: &[(u64, i64)]) -> Option<u32> {
    // How many, the first and the last.
    let mut each: HashMap<u64, (i64, i64, i64)> = HashMap::new();
    for (window, at) in made {
        let e = each.entry(*window).or_insert((0, *at, *at));
        *e = (e.0 + 1, e.1.min(*at), e.2.max(*at));
    }
    let (n, first, last) = each.into_values().max()?;
    (last - first >= SECOND / 4).then(|| ((n - 1) as f64 * SECOND as f64 / (last - first) as f64).round() as u32)
}
fn now() -> i64 {
    let t = unsafe { GetSystemTimePreciseAsFileTime() };
    (t.dwHighDateTime as i64) << 32 | t.dwLowDateTime as i64
}

/// Whose window the picture is for. None: only a question whether it could be shown.
fn read(direct3d9: bool, small: bool, data: &[u8]) -> Option<u64> {
    let size = if small { 4 } else { 8 };
    let mut window = [0; 8];
    window[..size].copy_from_slice(data.get(..size)?);
    let flags = data.get(size..size + 4)?;
    // DXGI_PRESENT_TEST. In Direct3D 9 the same bit means something else.
    (direct3d9 || flags[0] & 1 == 0).then_some(u64::from_le_bytes(window))
}
unsafe extern "system" fn heard(e: *mut EVENT_RECORD) {
    let Some(e) = e.as_ref().filter(|e| !e.UserData.is_null() && e.EventHeader.ProcessId == GAME.load(SeqCst)) else { return };
    let kind = (e.EventHeader.ProviderId, e.EventHeader.EventDescriptor.Id);
    if kind != DXGI && kind != D3D9 {
        return;
    }
    let data = std::slice::from_raw_parts(e.UserData as *const u8, e.UserDataLength as usize);
    let small = e.EventHeader.Flags as u32 & EVENT_HEADER_FLAG_32_BIT_HEADER != 0;
    if let (Some(window), Ok(mut m)) = (read(kind == D3D9, small, data), MADE.lock()) {
        m.push((window, e.EventHeader.TimeStamp));
    }
}

#[repr(C)]
struct Session {
    props: EVENT_TRACE_PROPERTIES,
    /// Windows writes the name here.
    name: [u16; 64],
}
impl Session {
    fn new() -> Session {
        let props = EVENT_TRACE_PROPERTIES {
            Wnode: WNODE_HEADER { BufferSize: size_of::<Session>() as u32, Flags: WNODE_FLAG_TRACED_GUID, ClientContext: 1, ..Default::default() },
            BufferSize: 16,
            FlushTimer: 1,
            LogFileMode: EVENT_TRACE_REAL_TIME_MODE,
            LoggerNameOffset: std::mem::offset_of!(Session, name) as u32,
            ..Default::default()
        };
        Session { props, name: [0; 64] }
    }
}
/// Whether the trace was there.
fn control(what: EVENT_TRACE_CONTROL) -> bool {
    unsafe { ControlTraceW(CONTROLTRACE_HANDLE::default(), NAME, &mut Session::new().props, what) == ERROR_SUCCESS }
}

struct Listener {
    trace: PROCESSTRACE_HANDLE,
    ear: Option<std::thread::JoinHandle<()>>,
}
impl Listener {
    fn open(pid: u32) -> std::result::Result<Listener, WIN32_ERROR> {
        let ok = |e: WIN32_ERROR| if e == ERROR_SUCCESS { Ok(()) } else { Err(e) };
        // One of an earlier copy that did not end properly would still be there.
        control(EVENT_TRACE_CONTROL_STOP);
        if let Ok(mut m) = MADE.lock() {
            m.clear();
        }
        unsafe {
            let mut session = CONTROLTRACE_HANDLE::default();
            ok(StartTraceW(&mut session, NAME, &mut Session::new().props))?;
            let listen = || {
                for (provider, event) in [DXGI, D3D9] {
                    // Only this event of this process, so the rest costs nothing: wanted, nothing, how many, which.
                    let only: [u16; 3] = [1, 1, event];
                    let mut filters = [
                        EVENT_FILTER_DESCRIPTOR { Ptr: &only as *const _ as u64, Size: size_of_val(&only) as u32, Type: EVENT_FILTER_TYPE_EVENT_ID },
                        EVENT_FILTER_DESCRIPTOR { Ptr: &pid as *const _ as u64, Size: size_of_val(&pid) as u32, Type: EVENT_FILTER_TYPE_PID },
                    ];
                    let how = ENABLE_TRACE_PARAMETERS { Version: ENABLE_TRACE_PARAMETERS_VERSION_2, EnableFilterDesc: filters.as_mut_ptr(), FilterDescCount: 2, ..Default::default() };
                    ok(EnableTraceEx2(session, &provider, EVENT_CONTROL_CODE_ENABLE_PROVIDER.0, TRACE_LEVEL_INFORMATION as u8, KINDS, 0, 0, Some(&how)))?;
                }
                let mut log = EVENT_TRACE_LOGFILEW {
                    LoggerName: PWSTR(NAME.as_ptr() as _),
                    Anonymous1: EVENT_TRACE_LOGFILEW_0 { ProcessTraceMode: PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD },
                    Anonymous2: EVENT_TRACE_LOGFILEW_1 { EventRecordCallback: Some(heard) },
                    ..Default::default()
                };
                let trace = OpenTraceW(&mut log);
                if trace.Value == u64::MAX {
                    return Err(GetLastError());
                }
                let ear = std::thread::Builder::new().name("pictures".into()).spawn(move || {
                    let _ = ProcessTrace(&[trace], None, None);
                });
                ear.map(|e| Listener { trace, ear: Some(e) }).map_err(|_| {
                    let _ = CloseTrace(trace);
                    ERROR_NOT_ENOUGH_MEMORY
                })
            };
            listen().inspect_err(|_| {
                control(EVENT_TRACE_CONTROL_STOP);
            })
        }
    }
}
impl Drop for Listener {
    fn drop(&mut self) {
        control(EVENT_TRACE_CONTROL_STOP);
        unsafe {
            let _ = CloseTrace(self.trace);
        }
        if let Some(e) = self.ear.take() {
            let _ = e.join();
        }
    }
}

/// Whether Windows lets this program listen. It is the same permission as for the list of who uses the network.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Permission {
    Given,
    /// It is there, but only counts from the next time the user signs in.
    SignIn,
    Ask,
}
pub fn permission() -> Permission {
    static LOOKED: Mutex<Option<(Instant, Permission)>> = Mutex::new(None);
    let mut l = LOOKED.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, p)) = l.filter(|(at, p)| *p == Permission::Given || at.elapsed() < Duration::from_secs(2)) {
        return p;
    }
    let p = if [WinBuiltinPerfLoggingUsersSid, WinBuiltinAdministratorsSid].into_iter().any(member) {
        Permission::Given
    } else if traffic::allowed() {
        Permission::SignIn
    } else {
        Permission::Ask
    };
    *l = Some((Instant::now(), p));
    p
}
/// Whether this program runs with the rights of that group.
fn member(group: WELL_KNOWN_SID_TYPE) -> bool {
    unsafe {
        let mut sid = [0u32; 17];
        let (id, mut len) = (PSID(sid.as_mut_ptr() as _), size_of_val(&sid) as u32);
        let mut yes = BOOL::default();
        CreateWellKnownSid(group, None, Some(id), &mut len).is_ok() && CheckTokenMembership(None, id, &mut yes).is_ok() && yes.as_bool()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn questions_are_not_pictures() {
        let wide = |flags: u8| [7, 0, 0, 0, 1, 0, 0, 0, flags, 0, 0, 0, 1, 0, 0, 0];
        assert_eq!(read(false, false, &wide(0)), Some(0x1_0000_0007));
        assert_eq!(read(false, false, &wide(1)), None, "a test");
        assert_eq!(read(true, false, &wide(1)), Some(0x1_0000_0007), "not a test in Direct3D 9");
        assert_eq!(read(false, true, &[9, 0, 0, 0, 0, 2, 0, 0]), Some(9), "a game of 32 bits");
        assert_eq!(read(false, false, &[1, 2, 3]), None);
    }
    #[test]
    fn the_rate_is_that_of_one_window() {
        let each = |window: u64, n: i64, of: i64| (0..of).map(move |i| (window, 77 + i * SECOND / n));
        let made: Vec<_> = each(1, 45, 45).chain(each(2, 10, 10)).collect();
        assert_eq!(rate(&made), Some(45), "not added together");
        assert_eq!(rate(&each(1, 45, 20).collect::<Vec<_>>()), Some(45), "also over a shorter time");
        assert_eq!(rate(&each(1, 45, 3).collect::<Vec<_>>()), None, "too short");
        assert_eq!(rate(&[]), None, "nothing came: not known");
    }
    #[test]
    #[ignore = "counts the pictures of the process SMOOTH_PID"]
    fn of_a_running_game() {
        let pid = std::env::var("SMOOTH_PID").ok().and_then(|p| p.parse().ok()).expect("SMOOTH_PID");
        println!("{:?}", permission());
        let start = Instant::now();
        want(Some(pid));
        while per_second().is_none() && start.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        println!("first number after {:?}", start.elapsed());
        for _ in 0..10 {
            std::thread::sleep(Duration::from_secs(1));
            println!("fps {:?}", per_second());
        }
        want(None);
        std::thread::sleep(Duration::from_millis(600));
        assert!(!control(EVENT_TRACE_CONTROL_FLUSH), "no trace is left behind");
    }
}
