//! The numbers over a game: frames per second, graphics card, processor and memory. Only the letters, bottom left, with
//! nothing behind them, on a thread of their own. Clicks go through them.
//! It is an ordinary window on top, so a game in "exclusive" full screen covers it; one in borderless full screen does not.
use smooth_core::config::Numbers;
use smooth_platform::sensors::{Reading, Sensors};
use smooth_platform::{frames, util};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

/// The monitor it is wanted on, or 0.
static ON: AtomicIsize = AtomicIsize::new(0);
/// Whether its thread is there.
static WINDOW: AtomicIsize = AtomicIsize::new(0);

/// Which numbers are wanted.
static WANTED: Mutex<Option<Numbers>> = Mutex::new(None);

/// Whether the window only hides without a monitor, because the game still runs and may come back.
static STAY: AtomicBool = AtomicBool::new(false);
/// Quick looks that are left after it came up, until the first count of the pictures is there.
static QUICK: AtomicU32 = AtomicU32::new(0);

pub fn show(monitor: Option<isize>, numbers: Numbers, stay: bool) {
    *WANTED.lock().unwrap_or_else(|e| e.into_inner()) = Some(numbers);
    let m = monitor.unwrap_or(0);
    STAY.store(stay, SeqCst);
    let changed = ON.swap(m, SeqCst) != m;
    let window = WINDOW.load(SeqCst);
    if changed {
        QUICK.store(20, SeqCst);
    }
    if changed && window > 0 {
        // At once, not with its next look.
        let _ = unsafe { PostMessageW(Some(HWND(window as _)), WM_TIMER, WPARAM(1), LPARAM(0)) };
    }
    if m != 0 && WINDOW.compare_exchange(0, -1, SeqCst, SeqCst).is_ok() {
        util::thread("meter", || {
            let _ = run();
            WINDOW.store(0, SeqCst);
        });
    }
}

/// One line: its name, up to two numbers, and the colour of all of it (red, green, blue).
struct Row {
    name: &'static str,
    numbers: Vec<String>,
    colour: [u32; 3],
}
/// Each row has a colour of its own.
const YELLOW: [u32; 3] = [0xff, 0xe1, 0x4d];
const GREEN: [u32; 3] = [0x5c, 0xf0, 0x8a];
const PINK: [u32; 3] = [0xff, 0x8a, 0xd8];
const BLUE: [u32; 3] = [0x5c, 0xc8, 0xff];
const ORANGE: [u32; 3] = [0xff, 0x9f, 0x5c];
const ROWS: i32 = 5;

/// What is not known or not wanted is left out, and a row without any number too.
fn rows(fps: Option<u32>, r: &Reading, n: Numbers) -> Vec<Row> {
    let degrees = |t: Option<u32>| t.map(|t| format!("{t}°"));
    let percent = |p: Option<u32>| p.map(|p| format!("{p}%"));
    let size = |b: Option<u64>| b.map(|b| format!("{:.1} GB", b as f64 / (1u64 << 30) as f64));
    let row = |name, colour, numbers: [Option<String>; 2]| Row { name, colour, numbers: numbers.into_iter().flatten().collect() };
    let mut all = vec![
        row("FPS", YELLOW, [fps.filter(|_| n.fps).map(|f| f.to_string()), None]),
        row("GPU", GREEN, [degrees(r.gpu_temp.filter(|_| n.gpu_temp)), percent(r.gpu_load.filter(|_| n.gpu_load))]),
        row("MEM", PINK, [size(r.gpu_memory.filter(|_| n.gpu_memory)), None]),
        row("CPU", BLUE, [degrees(r.cpu_temp.filter(|_| n.cpu_temp)), percent(r.cpu_load.filter(|_| n.cpu_load))]),
        row("RAM", ORANGE, [size(r.memory.filter(|_| n.memory)), None]),
    ];
    all.retain(|r| !r.numbers.is_empty());
    all
}

/// The sensors, what they said last, and when.
struct Looked {
    sensors: Sensors,
    reading: Reading,
    at: Instant,
}
thread_local! {
    /// Only there while the window is.
    static LOOKED: RefCell<Option<Looked>> = const { RefCell::new(None) };
}
/// The sensors are asked once a second, more often would only cost time.
fn reading() -> Reading {
    LOOKED.with_borrow_mut(|l| {
        let l = l.get_or_insert_with(|| Looked { sensors: Sensors::open(), reading: Reading::default(), at: Instant::now() });
        if l.at.elapsed() >= Duration::from_millis(900) {
            l.reading = l.sensors.read();
            l.at = Instant::now();
        }
        l.reading.clone()
    })
}

fn run() -> Result<()> {
    unsafe {
        let module: HINSTANCE = GetModuleHandleW(None)?.into();
        let class = w!("SmoothMeter");
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(answer), hInstance: module, lpszClassName: class, ..Default::default() });
        let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let h = CreateWindowExW(style, class, w!("FPS"), WS_POPUP, 0, 0, 10, 10, None, None, Some(module), None)?;
        WINDOW.store(util::id(h), SeqCst);
        SetTimer(Some(h), 1, 500, None);
        place(h);
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    }
    LOOKED.set(None);
    Ok(())
}
/// In the bottom left corner of its monitor, above whatever has come to the top meanwhile.
unsafe fn place(h: HWND) {
    let on = ON.load(SeqCst);
    let Some(m) = util::monitors().into_iter().find(|m| m.id == on) else { return };
    let k = m.h as f32 / 1080.0;
    let line = (25.0 * k) as i32;
    let size = SIZE { cx: (190.0 * k) as i32, cy: line * ROWS };
    let gap = (14.0 * k) as i32;
    unsafe {
        paint(h, POINT { x: m.x + gap, y: m.y + m.h - size.cy - gap }, size, line);
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW);
    }
}

/// White letters on black say how much of each point is letter: 0 to 255. Around the letters there is a thin dark edge,
/// so that they can be read on a bright picture. The rest of the window is not there at all.
fn see_through(letter: u32, edge: u32, colour: [u32; 3]) -> u32 {
    let edge = edge.max(letter) * 3 / 4;
    let alpha = letter + edge * (255 - letter) / 255;
    let part = |c: u32| c * letter / 255;
    alpha << 24 | part(colour[0]) << 16 | part(colour[1]) << 8 | part(colour[2])
}
/// Colours the letters, line by line, in place.
fn colour(points: &mut [u32], width: usize, line: usize, colours: &[[u32; 3]]) {
    let letters: Vec<u32> = points.iter().map(|p| p & 255).collect();
    let height = letters.len() / width;
    for y in 0..height {
        for x in 0..width {
            let around = (y.saturating_sub(1)..=(y + 1).min(height - 1)).flat_map(|y| (x.saturating_sub(1)..=(x + 1).min(width - 1)).map(move |x| y * width + x));
            let edge = around.map(|i| letters[i]).max().unwrap_or(0);
            // The last colour also serves the empty lines below it.
            let c = colours.get(y / line).or(colours.last()).copied().unwrap_or_default();
            points[y * width + x] = see_through(letters[y * width + x], edge, c);
        }
    }
}
unsafe fn paint(h: HWND, at: POINT, size: SIZE, line: i32) {
    let wanted = WANTED.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or_default();
    let rows = rows(frames::per_second(), &reading(), wanted);
    // Hidden rows leave no hole: the others stand on the lower edge.
    let at = POINT { x: at.x, y: at.y + line * (ROWS - rows.len() as i32) };
    unsafe {
        let dc = CreateCompatibleDC(None);
        let head = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: size.cx, biHeight: -size.cy, biPlanes: 1, biBitCount: 32, ..Default::default() };
        let mut bits = std::ptr::null_mut();
        if let Ok(map) = CreateDIBSection(None, &BITMAPINFO { bmiHeader: head, ..Default::default() }, DIB_RGB_COLORS, &mut bits, None, 0) {
            let before = SelectObject(dc, map.into());
            // Bahnschrift comes with Windows 10 and 11: plain, even, like road signs.
            let font = CreateFontW(-(line * 4 / 5), 0, 0, 0, 700, 0, 0, 0, DEFAULT_CHARSET, Default::default(), Default::default(), ANTIALIASED_QUALITY, 0, w!("Bahnschrift"));
            let old = SelectObject(dc, font.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, COLORREF(0x00ff_ffff));
            for (n, row) in rows.iter().enumerate() {
                let top = n as i32 * line;
                // Names on the left, numbers below each other. One point is kept free for the edge of the letters.
                let words = std::iter::once((1, row.name)).chain(row.numbers.iter().enumerate().map(|(i, t)| (line * (22 + 22 * i as i32) / 10, t.as_str())));
                for (x, text) in words {
                    let mut r = RECT { left: x, top, right: size.cx, bottom: top + line };
                    let mut t: Vec<u16> = text.encode_utf16().collect();
                    DrawTextW(dc, &mut t, &mut r, DT_LEFT | DT_VCENTER | DT_SINGLELINE);
                }
            }
            let _ = GdiFlush();
            let colours: Vec<_> = rows.iter().map(|r| r.colour).collect();
            colour(std::slice::from_raw_parts_mut(bits as *mut u32, (size.cx * size.cy) as usize), size.cx as usize, line as usize, &colours);
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8, ..Default::default() };
            let _ = UpdateLayeredWindow(h, None, Some(&at), Some(&size), Some(dc), Some(&POINT::default()), COLORREF(0), Some(&blend), ULW_ALPHA);
            SelectObject(dc, old);
            let _ = DeleteObject(font.into());
            SelectObject(dc, before);
            let _ = DeleteObject(map.into());
        }
        let _ = DeleteDC(dc);
    }
}
unsafe extern "system" fn answer(h: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TIMER => {
                if ON.load(SeqCst) == 0 {
                    if STAY.load(SeqCst) {
                        let _ = ShowWindow(h, SW_HIDE);
                    } else {
                        let _ = DestroyWindow(h);
                    }
                } else {
                    place(h);
                    let quick = QUICK.load(SeqCst);
                    let waits = quick > 0 && frames::per_second().is_none();
                    QUICK.store(if waits { quick - 1 } else { 0 }, SeqCst);
                    SetTimer(Some(h), 1, if waits { 100 } else { 500 }, None);
                }
            }
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(h, msg, w, l),
        }
        LRESULT(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_letters_and_their_edge_are_there() {
        assert_eq!(see_through(0, 0, GREEN), 0, "nothing behind them");
        assert_eq!(see_through(255, 255, GREEN), 0xff5c_f08a);
        assert_eq!(see_through(0, 255, GREEN), 191 << 24, "the edge is dark");
        // Never brighter than its own opacity, which Windows expects.
        assert!((0..=255u32).map(|a| see_through(a, 255, YELLOW)).all(|p| (p >> 16 & 255) <= p >> 24));
    }
    #[test]
    fn what_is_not_known_is_left_out() {
        let names = |r: &[Row]| r.iter().map(|r| r.name).collect::<Vec<_>>();
        assert!(rows(None, &Reading::default(), Numbers::default()).is_empty());
        let some = rows(Some(144), &Reading { cpu_load: Some(12), memory: Some(3 << 30), ..Default::default() }, Numbers::default());
        assert_eq!(names(&some), ["FPS", "CPU", "RAM"]);
        assert_eq!((some[1].numbers.join(" "), some[2].numbers.join(" ")), ("12%".into(), "3.0 GB".into()));
        let all = Reading { gpu_temp: Some(51), gpu_load: Some(43), gpu_memory: Some(2 << 30), cpu_temp: Some(60), cpu_load: Some(12), memory: Some(3 << 30) };
        let some = rows(Some(60), &all, Numbers { fps: false, gpu_temp: false, cpu_temp: false, cpu_load: false, ..Default::default() });
        assert_eq!(names(&some), ["GPU", "MEM", "RAM"], "what is switched off is gone");
        assert_eq!(some[0].numbers, ["43%"]);
        let all = rows(Some(60), &all, Numbers::default());
        assert_eq!(names(&all), ["FPS", "GPU", "MEM", "CPU", "RAM"]);
        assert_eq!(all[1].numbers, ["51°", "43%"]);
        assert!(all.iter().enumerate().all(|(i, a)| all[..i].iter().all(|b| a.colour != b.colour)), "each has its own colour");
    }
    #[test]
    #[ignore = "shows it on the screen for eight seconds"]
    fn on_this_screen() {
        frames::want(true);
        let few = Numbers { gpu_temp: false, cpu_temp: false, memory: false, ..Default::default() };
        show(util::monitors().first().map(|m| m.id), few, false);
        std::thread::sleep(Duration::from_secs(8));
        show(None, few, false);
        frames::want(false);
        std::thread::sleep(Duration::from_secs(1));
    }
}
