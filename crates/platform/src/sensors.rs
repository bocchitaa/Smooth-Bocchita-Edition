//! Load, temperature and memory of the graphics card and the processor, for the numbers over a game.
//!
//! Only what Windows and the graphics driver that is already there tell. Whatever they do not tell is `None`.
use crate::stats;
use std::collections::HashMap;
use std::ffi::c_void;
use std::sync::OnceLock;
use windows::core::*;
use windows::Wdk::Graphics::Direct3D::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::Com::CoTaskMemAlloc;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Performance::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// Degrees Celsius. Not for graphics inside the processor: that is the same piece as the processor.
    pub gpu_temp: Option<u32>,
    /// Percent.
    pub gpu_load: Option<u32>,
    /// Bytes the graphics card uses.
    pub gpu_memory: Option<u64>,
    pub cpu_temp: Option<u32>,
    pub cpu_load: Option<u32>,
    /// Bytes of the PC's memory in use.
    pub memory: Option<u64>,
}

pub struct Sensors {
    card: Option<LUID>,
    counters: Option<Counters>,
    amd: Option<Amd>,
    /// Idle and total time of the processor, at the last look.
    cpu: (u64, u64),
}

impl Sensors {
    pub fn open() -> Sensors {
        Sensors { card: fastest_card().ok(), counters: Counters::open(), amd: Amd::open(), cpu: stats::cpu_times() }
    }
    /// Loads are averages since the last look, so look about once a second.
    pub fn read(&mut self) -> Reading {
        let (idle, total) = stats::cpu_times();
        let (idle_since, since) = (idle.saturating_sub(self.cpu.0), total.saturating_sub(self.cpu.1));
        self.cpu = (idle, total);
        let mut r = Reading {
            gpu_temp: self.card.filter(|_| !built_in()).and_then(card_temperature),
            cpu_temp: self.amd.as_ref().and_then(Amd::processor_temperature),
            cpu_load: (since > 0).then(|| 100 - (idle_since * 100 / since).min(100) as u32),
            memory: stats::memory_used(),
            ..Default::default()
        };
        if let (Some(c), Some(card)) = (&self.counters, self.card) {
            if unsafe { PdhCollectQueryData(c.query) } == 0 {
                // The counters name the card like this.
                let card = format!("luid_0x{:08x}_0x{:08x}", card.HighPart, card.LowPart);
                // More than time: a processor above its usual speed does more in it. Task Manager counts like this.
                if let Some(work) = value(c.work) {
                    r.cpu_load = Some(work.round().min(100.0) as u32);
                }
                r.gpu_load = values(c.load).map(|v| busiest_part(&v, &card));
                let sum = |counter| values(counter).map(|v| v.iter().filter(|(name, _)| name.contains(&card)).map(|(_, n)| *n as u64).sum::<u64>());
                // A card inside the processor has little memory of its own and borrows the rest.
                r.gpu_memory = sum(c.own_memory).map(|own| own + sum(c.borrowed_memory).unwrap_or(0));
            }
        }
        r
    }
}

/// The card games run on, if there are several.
fn fastest() -> Result<IDXGIAdapter1> {
    unsafe { CreateDXGIFactory1::<IDXGIFactory6>()?.EnumAdapterByGpuPreference(0, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE) }
}
fn fastest_card() -> Result<LUID> {
    Ok(unsafe { fastest()?.GetDesc1() }?.AdapterLuid)
}
/// Whether games run on graphics inside the processor. They share the memory of the PC. Asked once.
pub fn built_in() -> bool {
    static KNOWN: OnceLock<bool> = OnceLock::new();
    let ask = || unsafe {
        let mut device: Option<ID3D11Device> = None;
        D3D11CreateDevice(&fastest()?, D3D_DRIVER_TYPE_UNKNOWN, Default::default(), Default::default(), None, D3D11_SDK_VERSION, Some(&mut device), None, None)?;
        let mut told = D3D11_FEATURE_DATA_D3D11_OPTIONS2::default();
        device.ok_or_else(|| Error::from(DXGI_ERROR_NOT_FOUND))?.CheckFeatureSupport(D3D11_FEATURE_D3D11_OPTIONS2, &mut told as *mut _ as _, size_of_val(&told) as u32)?;
        Result::Ok(told.UnifiedMemoryArchitecture.as_bool())
    };
    *KNOWN.get_or_init(|| ask().unwrap_or(false))
}

/// What Task Manager shows too. Windows counts in tenths of a degree, and says 0 if the driver does not know.
fn card_temperature(card: LUID) -> Option<u32> {
    unsafe {
        let mut open = D3DKMT_OPENADAPTERFROMLUID { AdapterLuid: card, ..Default::default() };
        D3DKMTOpenAdapterFromLuid(&mut open).ok().ok()?;
        let mut data = D3DKMT_ADAPTER_PERFDATA::default();
        let mut ask = D3DKMT_QUERYADAPTERINFO {
            hAdapter: open.hAdapter,
            Type: KMTQAITYPE_ADAPTERPERFDATA,
            pPrivateDriverData: &mut data as *mut _ as _,
            PrivateDriverDataSize: size_of::<D3DKMT_ADAPTER_PERFDATA>() as u32,
        };
        let told = D3DKMTQueryAdapterInfo(&mut ask).is_ok();
        let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: open.hAdapter });
        (told && data.Temperature > 0).then_some(data.Temperature / 10)
    }
}

/// The performance counters of Windows.
struct Counters {
    query: PDH_HQUERY,
    work: PDH_HCOUNTER,
    load: PDH_HCOUNTER,
    own_memory: PDH_HCOUNTER,
    borrowed_memory: PDH_HCOUNTER,
}
impl Counters {
    fn open() -> Option<Counters> {
        unsafe {
            let mut query = PDH_HQUERY::default();
            if PdhOpenQueryW(None, 0, &mut query) != 0 {
                return None;
            }
            let add = |path: PCWSTR| {
                let mut c = PDH_HCOUNTER::default();
                PdhAddEnglishCounterW(query, path, 0, &mut c);
                c
            };
            let c = Counters {
                query,
                work: add(w!(r"\Processor Information(_Total)\% Processor Utility")),
                load: add(w!(r"\GPU Engine(*)\Utilization Percentage")),
                own_memory: add(w!(r"\GPU Adapter Memory(*)\Dedicated Usage")),
                borrowed_memory: add(w!(r"\GPU Adapter Memory(*)\Shared Usage")),
            };
            // A load is the difference between two looks. This is the first.
            PdhCollectQueryData(query);
            Some(c)
        }
    }
}
impl Drop for Counters {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query) };
    }
}
/// A counter without parts.
fn value(counter: PDH_HCOUNTER) -> Option<f64> {
    let mut v = PDH_FMT_COUNTERVALUE::default();
    let told = unsafe { PdhGetFormattedCounterValue(counter, PDH_FMT_DOUBLE, None, &mut v) } == 0 && v.CStatus == 0;
    told.then_some(unsafe { v.Anonymous.doubleValue })
}
/// Every part a counter has a number for, with its name in small letters.
fn values(counter: PDH_HCOUNTER) -> Option<Vec<(String, f64)>> {
    unsafe {
        let (mut bytes, mut count) = (0, 0);
        PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, None);
        if bytes == 0 {
            return None;
        }
        // The names are written behind the list, in the same piece of memory.
        let mut room = vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); (bytes as usize).div_ceil(size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>())];
        if PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut bytes, &mut count, Some(room.as_mut_ptr())) != 0 {
            return None;
        }
        let good = room[..count as usize].iter().filter(|i| i.FmtValue.CStatus == 0);
        Some(good.map(|i| (i.szName.to_string().unwrap_or_default().to_lowercase(), i.FmtValue.Anonymous.doubleValue)).collect())
    }
}
/// A card has several parts, and each program its own share of them. As in Task Manager, the busiest part counts.
fn busiest_part(all: &[(String, f64)], card: &str) -> u32 {
    let mut parts: HashMap<&str, f64> = HashMap::new();
    for (name, load) in all {
        // pid_1234_luid_0x00000000_0x0000aed4_phys_0_eng_0_engtype_3d
        if let Some(at) = name.find(card) {
            *parts.entry(&name[at..]).or_default() += load;
        }
    }
    parts.values().fold(0.0f64, |a, b| a.max(*b)).round().min(100.0) as u32
}

/// AMD's graphics driver also knows the temperature of a processor with graphics inside (its library "ADL").
struct Amd {
    context: *mut c_void,
    cards: i32,
    ask: AskSensors,
    close: unsafe extern "system" fn(*mut c_void) -> i32,
}
type AskSensors = unsafe extern "system" fn(*mut c_void, i32, *mut AmdSensors) -> i32;
#[repr(C)]
struct AmdSensors {
    size: i32,
    /// (is it there, its value)
    list: [(i32, i32); 256],
}
/// ADL_PMLOG_TEMPERATURE_CPU
const PROCESSOR_TEMPERATURE: usize = 32;

unsafe extern "system" fn memory_for_amd(size: i32) -> *mut c_void {
    unsafe { CoTaskMemAlloc(size.max(0) as usize) }
}
impl Amd {
    fn open() -> Option<Amd> {
        unsafe {
            // Only there with a graphics driver of AMD, and only looked for in the folder of Windows.
            let library = LoadLibraryExW(w!("atiadlxx.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let find = |name: PCSTR| GetProcAddress(library, name);
            type Memory = unsafe extern "system" fn(i32) -> *mut c_void;
            let create: unsafe extern "system" fn(Memory, i32, *mut *mut c_void) -> i32 = std::mem::transmute(find(s!("ADL2_Main_Control_Create"))?);
            let count: unsafe extern "system" fn(*mut c_void, *mut i32) -> i32 = std::mem::transmute(find(s!("ADL2_Adapter_NumberOfAdapters_Get"))?);
            let ask: AskSensors = std::mem::transmute(find(s!("ADL2_New_QueryPMLogData_Get"))?);
            let close = std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "system" fn(*mut c_void) -> i32>(find(s!("ADL2_Main_Control_Destroy"))?);
            let mut amd = Amd { context: std::ptr::null_mut(), cards: 0, ask, close };
            if create(memory_for_amd, 1, &mut amd.context) != 0 || amd.context.is_null() {
                return None;
            }
            (count(amd.context, &mut amd.cards) == 0).then_some(amd)
        }
    }
    fn processor_temperature(&self) -> Option<u32> {
        (0..self.cards).find_map(|card| {
            let mut s = AmdSensors { size: 0, list: [(0, 0); 256] };
            let told = unsafe { (self.ask)(self.context, card, &mut s) } == 0;
            let (there, degrees) = s.list[PROCESSOR_TEMPERATURE];
            (told && there != 0 && (1..150).contains(&degrees)).then_some(degrees as u32)
        })
    }
}
impl Drop for Amd {
    fn drop(&mut self) {
        if !self.context.is_null() {
            unsafe { (self.close)(self.context) };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_busiest_part_of_the_right_card_counts() {
        let all = [("pid_1_luid_a_eng_0", 30.0), ("pid_2_luid_a_eng_0", 25.4), ("pid_2_luid_a_eng_1", 40.0), ("pid_1_luid_b_eng_0", 90.0)];
        let all: Vec<_> = all.iter().map(|(n, v)| (n.to_string(), *v)).collect();
        assert_eq!(busiest_part(&all, "luid_a"), 55);
        assert_eq!(busiest_part(&all, "luid_c"), 0);
    }
    #[test]
    #[ignore = "shows what this computer tells"]
    fn on_this_computer() {
        let mut s = Sensors::open();
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_secs(1));
            println!("{:?}", s.read());
        }
    }
}
