//! Which programs use the network. Windows tells it through its own event trace, which is only
//! listened to while somebody looks. Only who and how much is read, not with whom or what.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::NetManagement::*;
use windows::Win32::Security::Authorization::ConvertStringSidToSidW;
use windows::Win32::Security::*;
use windows::Win32::System::Diagnostics::Etw::*;
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// What one program gets and sends, in bytes per second. No `exe`: Windows itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub exe: String,
    pub down: f64,
    pub up: f64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Traffic {
    /// The first numbers are on their way.
    #[default]
    Waiting,
    Programs(Vec<Use>),
    /// Windows wants the user's permission first.
    Ask,
    /// The permission is there, but only counts from the next time the user signs in.
    SignIn,
    Failed,
}

/// Microsoft-Windows-TCPIP. "Kernel-Network" would be simpler, but newer builds of Windows 11 keep it for administrators.
const NETWORK: GUID = GUID::from_u128(0x2f07e2ee_15db_40f1_90ef_9d7ba282188a);
const NAME: PCWSTR = w!("Smooth network use");
/// Sending, receiving and connecting.
const KINDS: u64 = 0x7_0000_0000;
/// The only events wanted, see `read`. Without this list there would be many more for each packet.
const EVENTS: [u16; 10] = [1017, 1031, 1033, 1040, 1043, 1074, 1169, 1170, 1300, 1332];

/// What an event says.
#[derive(Debug, PartialEq)]
enum Said {
    /// This connection belongs to that process. None: it stays in this computer.
    Owner(u64, Option<u32>),
    Closed(u64),
    /// Bytes on a connection, and whether they were sent.
    Tcp(u64, u64, bool),
    /// Bytes without a connection, by a process.
    Udp(u32, u64, bool),
}
fn read(event: u16, data: &[u8]) -> Option<Said> {
    let small = |at: usize| data.get(at..at + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let big = |at: usize| Some(small(at)? as u64 | (small(at + 4)? as u64) << 32);
    // An address with its length in front: does it lead back to this computer? And where does the next one start?
    let address = |at: usize| -> Option<(bool, usize)> {
        let len = small(at)? as usize;
        let a = data.get(at + 4..(at + 4).checked_add(len)?)?;
        let here = match a.first() {
            Some(2) => a.get(4) == Some(&127),
            Some(23) => a.get(8..24).is_some_and(|ip| ip == std::net::Ipv6Addr::LOCALHOST.octets()),
            _ => false,
        };
        Some((here, at + 4 + len))
    };
    match event {
        1300 => {
            let (here, next) = address(address(8)?.1)?;
            Some(Said::Owner(big(0)?, small(next + 4).filter(|_| !here)))
        }
        1017 | 1031 | 1033 | 1040 | 1043 => {
            let (here, next) = address(address(0)?.1)?;
            let connection = big(next + 12)?;
            Some(if matches!(event, 1040 | 1043) { Said::Closed(connection) } else { Said::Owner(connection, small(next + 4).filter(|_| !here)) })
        }
        1074 => Some(Said::Tcp(big(0)?, small(8)? as u64, false)),
        1332 => Some(Said::Tcp(big(0)?, small(16)? as u64, true)),
        1169 | 1170 => {
            let (here, next) = address(address(16)?.1)?;
            (!here).then_some(Said::Udp(small(next)?, small(12)? as u64, event == 1169))
        }
        _ => None,
    }
}

/// Bytes in and out by process, and whose each connection is.
#[derive(Default)]
struct Book {
    owners: HashMap<u64, u32>,
    bytes: HashMap<u32, (u64, u64)>,
}
impl Book {
    fn write(&mut self, said: Said) {
        let (pid, size, sent) = match said {
            Said::Owner(c, Some(pid)) => {
                self.owners.insert(c, pid);
                return;
            }
            Said::Owner(c, None) | Said::Closed(c) => {
                self.owners.remove(&c);
                return;
            }
            Said::Tcp(c, size, sent) => match self.owners.get(&c) {
                Some(pid) => (*pid, size, sent),
                None => return,
            },
            Said::Udp(pid, size, sent) => (pid, size, sent),
        };
        let b = self.bytes.entry(pid).or_default();
        *(if sent { &mut b.1 } else { &mut b.0 }) += size;
    }
}
type Counts = Mutex<Book>;

unsafe extern "system" fn heard(e: *mut EVENT_RECORD) {
    let Some(e) = e.as_ref().filter(|e| e.EventHeader.ProviderId == NETWORK && !e.UserData.is_null() && !e.UserContext.is_null()) else { return };
    let data = std::slice::from_raw_parts(e.UserData as *const u8, e.UserDataLength as usize);
    let Some(said) = read(e.EventHeader.EventDescriptor.Id, data) else { return };
    // `Meter` keeps this alive until the listening thread has ended.
    if let Ok(mut b) = (*(e.UserContext as *const Counts)).lock() {
        b.write(said);
    }
}

/// Only `EVENTS`, laid out as Windows wants it.
#[repr(C)]
struct Only {
    wanted: u8,
    reserved: u8,
    count: u16,
    events: [u16; EVENTS.len()],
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
            BufferSize: 64,
            FlushTimer: 1,
            LogFileMode: EVENT_TRACE_REAL_TIME_MODE,
            LoggerNameOffset: std::mem::offset_of!(Session, name) as u32,
            ..Default::default()
        };
        Session { props, name: [0; 64] }
    }
}
fn stop() {
    unsafe {
        let _ = ControlTraceW(CONTROLTRACE_HANDLE::default(), NAME, &mut Session::new().props, EVENT_TRACE_CONTROL_STOP);
    }
}

pub struct Meter {
    counts: Arc<Counts>,
    trace: PROCESSTRACE_HANDLE,
    ear: Option<std::thread::JoinHandle<()>>,
    since: Instant,
    /// Whose process that is, and what each program did lately.
    paths: HashMap<u32, String>,
    lately: HashMap<String, (f64, f64)>,
}
impl Meter {
    pub fn open() -> std::result::Result<Meter, WIN32_ERROR> {
        let ok = |e: WIN32_ERROR| if e == ERROR_SUCCESS { Ok(()) } else { Err(e) };
        // One of an earlier copy that did not end properly would still be there.
        stop();
        unsafe {
            let mut session = CONTROLTRACE_HANDLE::default();
            ok(StartTraceW(&mut session, NAME, &mut Session::new().props))?;
            let counts = Arc::new(Counts::default());
            let listen = || {
                let only = Only { wanted: 1, reserved: 0, count: EVENTS.len() as u16, events: EVENTS };
                let mut filter = EVENT_FILTER_DESCRIPTOR { Ptr: &only as *const _ as u64, Size: size_of::<Only>() as u32, Type: EVENT_FILTER_TYPE_EVENT_ID };
                let how = ENABLE_TRACE_PARAMETERS { Version: ENABLE_TRACE_PARAMETERS_VERSION_2, EnableFilterDesc: &mut filter, FilterDescCount: 1, ..Default::default() };
                ok(EnableTraceEx2(session, &NETWORK, EVENT_CONTROL_CODE_ENABLE_PROVIDER.0, TRACE_LEVEL_INFORMATION as u8, KINDS, 0, 0, Some(&how)))?;
                let mut log = EVENT_TRACE_LOGFILEW {
                    LoggerName: PWSTR(NAME.as_ptr() as _),
                    Anonymous1: EVENT_TRACE_LOGFILEW_0 { ProcessTraceMode: PROCESS_TRACE_MODE_REAL_TIME | PROCESS_TRACE_MODE_EVENT_RECORD },
                    Anonymous2: EVENT_TRACE_LOGFILEW_1 { EventRecordCallback: Some(heard) },
                    Context: Arc::as_ptr(&counts) as _,
                    ..Default::default()
                };
                let trace = OpenTraceW(&mut log);
                if trace.Value == u64::MAX {
                    return Err(GetLastError());
                }
                let ear = std::thread::Builder::new().name("traffic".into()).spawn(move || {
                    let _ = ProcessTrace(&[trace], None, None);
                });
                // Now that somebody listens: which connections are there already?
                let _ = EnableTraceEx2(session, &NETWORK, EVENT_CONTROL_CODE_CAPTURE_STATE.0, TRACE_LEVEL_INFORMATION as u8, KINDS, 0, 0, None);
                ear.map(|e| (trace, e)).map_err(|_| {
                    let _ = CloseTrace(trace);
                    ERROR_NOT_ENOUGH_MEMORY
                })
            };
            let (trace, ear) = listen().inspect_err(|_| stop())?;
            Ok(Meter { counts, trace, ear: Some(ear), since: Instant::now(), paths: HashMap::new(), lately: HashMap::new() })
        }
    }
    /// The busiest programs since the last look, those of one program added together.
    pub fn sample(&mut self, n: usize) -> Vec<Use> {
        let counts = self.counts.lock().map(|mut c| std::mem::take(&mut c.bytes)).unwrap_or_default();
        let time = self.since.elapsed().as_secs_f64().max(0.05);
        self.since = Instant::now();
        let mut now: HashMap<String, (f64, f64)> = HashMap::new();
        for (pid, (down, up)) in counts {
            let exe = self.paths.entry(pid).or_insert_with(|| crate::util::process_path(pid).unwrap_or_default());
            let u = now.entry(exe.clone()).or_default();
            *u = (u.0 + down as f64 / time, u.1 + up as f64 / time);
        }
        blend(&mut self.lately, now);
        busiest(&self.lately, n)
    }
}
impl Drop for Meter {
    fn drop(&mut self) {
        stop();
        unsafe {
            let _ = CloseTrace(self.trace);
        }
        // Only then nobody writes to the counts any more.
        if let Some(e) = self.ear.take() {
            let _ = e.join();
        }
    }
}
/// Traffic comes in bursts. Half of what was before stays, so that the list can be read.
fn blend(lately: &mut HashMap<String, (f64, f64)>, now: HashMap<String, (f64, f64)>) {
    for (exe, u) in &now {
        lately.entry(exe.clone()).or_insert(*u);
    }
    lately.retain(|exe, was| {
        let new = now.get(exe).copied().unwrap_or_default();
        *was = ((was.0 + new.0) / 2.0, (was.1 + new.1) / 2.0);
        was.0 + was.1 >= 16.0
    });
}
fn busiest(lately: &HashMap<String, (f64, f64)>, n: usize) -> Vec<Use> {
    let mut v: Vec<_> = lately.iter().map(|(exe, u)| Use { exe: exe.clone(), down: u.0, up: u.1 }).collect();
    v.sort_by(|a, b| (b.down + b.up).total_cmp(&(a.down + a.up)).then_with(|| a.exe.cmp(&b.exe)));
    v.truncate(n);
    v
}

/// Measures while it is asked, and says what is in the way if it cannot.
#[derive(Default)]
pub struct Watch(Option<Meter>);
impl Watch {
    pub fn look(&mut self, n: usize) -> Traffic {
        if let Some(m) = &mut self.0 {
            return Traffic::Programs(m.sample(n));
        }
        match Meter::open() {
            Ok(m) => {
                self.0 = Some(m);
                Traffic::Waiting
            }
            Err(ERROR_ACCESS_DENIED) if allowed() => Traffic::SignIn,
            Err(ERROR_ACCESS_DENIED) => Traffic::Ask,
            Err(_) => Traffic::Failed,
        }
    }
    pub fn end(&mut self) {
        self.0 = None;
    }
    pub fn on(&self) -> bool {
        self.0.is_some()
    }
}

// The permission: Windows lets the members of "Performance Log Users" listen to such traces.

/// The user this program runs as.
pub fn user() -> Option<String> {
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        // Aligned for the pointer it starts with.
        let (mut buf, mut len) = ([0u64; 32], 0);
        let got = GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr() as _), size_of_val(&buf) as u32, &mut len);
        let _ = CloseHandle(token);
        got.ok()?;
        text_of((*(buf.as_ptr() as *const TOKEN_USER)).User.Sid, |s, out| ConvertSidToStringSidW(s, out))
    }
}
unsafe fn text_of(sid: PSID, convert: impl Fn(PSID, *mut PWSTR) -> Result<()>) -> Option<String> {
    let mut out = PWSTR::null();
    convert(sid, &mut out).ok()?;
    let s = out.to_string().ok();
    let _ = LocalFree(Some(HLOCAL(out.0 as _)));
    s
}
/// The group goes by another name in every language.
fn group() -> Option<HSTRING> {
    unsafe {
        let mut sid = [0u32; 17];
        let (id, mut len) = (PSID(sid.as_mut_ptr() as _), size_of_val(&sid) as u32);
        CreateWellKnownSid(WinBuiltinPerfLoggingUsersSid, None, Some(id), &mut len).ok()?;
        let (mut name, mut n, mut domain, mut d, mut kind) = ([0u16; 256], 256, [0u16; 256], 256, SID_NAME_USE::default());
        LookupAccountSidW(None, id, Some(PWSTR(name.as_mut_ptr())), &mut n, Some(PWSTR(domain.as_mut_ptr())), &mut d, &mut kind).ok()?;
        Some(HSTRING::from(crate::util::text(&name)))
    }
}
/// Whether the user is in the group, whatever this session knows about it.
pub fn allowed() -> bool {
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    let (Some(g), Some(me)) = (group(), user()) else { return false };
    unsafe {
        let (mut buf, mut read, mut total) = (std::ptr::null_mut(), 0, 0);
        if NetLocalGroupGetMembers(None, &g, 0, &mut buf, MAX_PREFERRED_LENGTH, &mut read, &mut total, None) != 0 || buf.is_null() {
            return false;
        }
        let members = std::slice::from_raw_parts(buf as *const LOCALGROUP_MEMBERS_INFO_0, read as usize);
        let found = members.iter().any(|m| text_of(m.lgrmi0_sid, |s, out| ConvertSidToStringSidW(s, out)).as_ref() == Some(&me));
        NetApiBufferFree(Some(buf as _));
        found
    }
}
/// A person's account, not a group or a part of Windows.
fn person(sid: &str) -> bool {
    ["S-1-5-21-", "S-1-12-1-"].iter().any(|p| sid.starts_with(p)) && sid.len() < 100 && sid[2..].bytes().all(|b| b.is_ascii_digit() || b == b'-')
}
/// Let that user listen. Needs administrator rights.
pub fn allow(sid: &str) -> Result<()> {
    let no = |e: WIN32_ERROR| Error::from(e.to_hresult());
    if !person(sid) {
        return Err(no(ERROR_INVALID_SID));
    }
    let g = group().ok_or_else(|| no(ERROR_NO_SUCH_GROUP))?;
    unsafe {
        let mut id = PSID::default();
        ConvertStringSidToSidW(&HSTRING::from(sid), &mut id)?;
        let who = LOCALGROUP_MEMBERS_INFO_0 { lgrmi0_sid: id };
        let e = NetLocalGroupAddMembers(None, &g, 0, &who as *const _ as _, 1);
        let _ = LocalFree(Some(HLOCAL(id.0)));
        match WIN32_ERROR(e) {
            ERROR_SUCCESS | ERROR_MEMBER_IN_ALIAS => Ok(()),
            e => Err(no(e)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Values one after another, as Windows packs them.
    fn pack(parts: &[&[u8]]) -> Vec<u8> {
        parts.concat()
    }
    fn four(ip: [u8; 4]) -> Vec<u8> {
        pack(&[&16u32.to_le_bytes(), &[2, 0, 1, 187], &ip, &[0; 8]])
    }
    fn six(ip: std::net::Ipv6Addr) -> Vec<u8> {
        pack(&[&28u32.to_le_bytes(), &[23, 0, 1, 187, 0, 0, 0, 0], &ip.octets(), &[0; 4]])
    }
    #[test]
    fn only_what_leaves_or_reaches_the_computer_counts() {
        let n = |v: u32| v.to_le_bytes();
        let connection = 0xffff_a10b_0000_1230u64.to_le_bytes();
        let c = u64::from_le_bytes(connection);
        let new = |to: &[u8]| pack(&[&four([192, 168, 1, 5]), to, &n(0), &n(42), &n(1), &connection, &[0; 8]]);
        let there = |to: &[u8]| pack(&[&connection, &four([192, 168, 1, 5]), to, &n(4), &n(42), &[0; 16]]);
        let far = std::net::Ipv6Addr::new(0x2606, 0x4700, 0, 0, 0, 0, 0, 1);
        for to in [four([1, 1, 1, 1]), six(far)] {
            assert_eq!(read(1033, &new(&to)), Some(Said::Owner(c, Some(42))));
            assert_eq!(read(1300, &there(&to)), Some(Said::Owner(c, Some(42))));
        }
        for to in [four([127, 0, 0, 1]), six(std::net::Ipv6Addr::LOCALHOST)] {
            assert_eq!(read(1033, &new(&to)), Some(Said::Owner(c, None)));
            assert_eq!(read(1300, &there(&to)), Some(Said::Owner(c, None)));
        }
        assert_eq!(read(1043, &new(&four([1, 1, 1, 1]))), Some(Said::Closed(c)));
        let came = pack(&[&connection, &n(1500), &n(7)]);
        let went = pack(&[&connection, &n(1), &n(2), &n(900), &n(7)]);
        assert_eq!((read(1074, &came), read(1332, &went)), (Some(Said::Tcp(c, 1500, false)), Some(Said::Tcp(c, 900, true))));
        let udp = |to: &[u8]| pack(&[&connection, &n(1), &n(300), &four([192, 168, 1, 5]), to, &n(42), &[0; 8]]);
        assert_eq!(read(1170, &udp(&six(far))), Some(Said::Udp(42, 300, false)));
        assert_eq!(read(1169, &udp(&four([127, 0, 0, 1]))), None);
        // Cut off anywhere, or with a silly length.
        for (e, d) in [(1033, new(&six(far))), (1300, there(&six(far))), (1169, udp(&six(far))), (1074, came), (1332, went)] {
            for n in 0..d.len() {
                let _ = read(e, &d[..n]);
            }
        }
        let _ = read(1300, &[0xff; 40]);
    }
    #[test]
    fn bytes_go_to_the_owner_of_the_connection() {
        let mut b = Book::default();
        for s in [Said::Tcp(1, 5, false), Said::Owner(1, Some(42)), Said::Tcp(1, 100, false), Said::Tcp(1, 7, true), Said::Udp(42, 20, false), Said::Owner(2, None), Said::Tcp(2, 9, true)] {
            b.write(s);
        }
        assert_eq!(b.bytes, HashMap::from([(42, (120, 7))]));
        b.write(Said::Closed(1));
        b.write(Said::Tcp(1, 100, false));
        assert_eq!(b.bytes[&42].0, 120);
    }
    #[test]
    #[ignore = "listens to the real network for some seconds"]
    fn on_this_computer() {
        let mut w = Watch::default();
        for _ in 0..5 {
            println!("{:?}", w.look(4));
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
        assert!(matches!(w.look(4), Traffic::Programs(v) if !v.is_empty()));
    }
    #[test]
    fn the_busiest_come_first_and_the_quiet_ones_leave() {
        let now = |v: &[(&str, f64, f64)]| v.iter().map(|x| (x.0.to_string(), (x.1, x.2))).collect::<HashMap<_, _>>();
        let mut l = HashMap::new();
        blend(&mut l, now(&[("a", 100.0, 0.0), ("b", 5000.0, 10.0), ("c", 0.0, 900.0)]));
        let names = |l: &HashMap<_, _>, n| busiest(l, n).into_iter().map(|u| u.exe).collect::<String>();
        assert_eq!((names(&l, 9).as_str(), names(&l, 2).as_str()), ("bca", "bc"));
        assert_eq!(busiest(&l, 1)[0].down, 5000.0, "the first look is not halved");
        for _ in 0..20 {
            blend(&mut l, now(&[("a", 100.0, 0.0)]));
        }
        assert_eq!(names(&l, 9), "a");
    }
    #[test]
    fn only_people_are_let_in() {
        assert!(person("S-1-5-21-1-2-3-1001") && person("S-1-12-1-1-2-3-4"));
        for s in ["", "S-1-1-0", "S-1-5-32-545", "S-1-5-11", "Everyone", "S-1-5-21-1 /x", "S-1-5-21-é"] {
            assert!(!person(s), "{s}");
        }
        assert!(user().is_some_and(|u| u.starts_with("S-1-")));
        assert!(group().is_some());
    }
}
