//! How many pictures per second reach the screen, games included.
//!
//! Windows' own counter of the compositor stands still on newer builds and never knew games that go round it. Copying
//! the desktop ("desktop duplication") reports how many pictures were made since the last look, for whatever is on the
//! screen. Nothing is read from the pictures themselves, and no other program is touched. It only runs while wanted.
use crate::util;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering::SeqCst};
use std::time::{Duration, Instant};
use windows::core::{Interface, Result};
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::*;

static WANTED: AtomicBool = AtomicBool::new(false);
static RUNNING: AtomicBool = AtomicBool::new(false);
/// Below zero: not known.
static NOW: AtomicI32 = AtomicI32::new(-1);

/// Pictures per second, counted over the last second, or `None` while Windows does not tell.
pub fn per_second() -> Option<u32> {
    u32::try_from(NOW.load(SeqCst)).ok()
}

/// Start or stop counting. Cheap to call again and again.
pub fn want(on: bool) {
    WANTED.store(on, SeqCst);
    if on && !RUNNING.swap(true, SeqCst) {
        util::thread("frames", || {
            loop {
                // While a game changes the screen this fails. Each try costs the graphics card something, so they get rarer.
                let mut pause = Duration::from_millis(250);
                while WANTED.load(SeqCst) {
                    let tried = Instant::now();
                    if let Ok(eye) = Eye::open() {
                        eye.watch();
                    }
                    pause = if tried.elapsed() > Duration::from_secs(10) { Duration::from_millis(250) } else { (pause * 2).min(Duration::from_secs(16)) };
                    // Another resolution, the lock screen, or a graphics card that does not take part.
                    NOW.store(-1, SeqCst);
                    let until = Instant::now() + pause;
                    while WANTED.load(SeqCst) && Instant::now() < until {
                        std::thread::sleep(Duration::from_millis(250));
                    }
                }
                NOW.store(-1, SeqCst);
                RUNNING.store(false, SeqCst);
                // Wanted again in the moment between the two?
                if !WANTED.load(SeqCst) || RUNNING.swap(true, SeqCst) {
                    return;
                }
            }
        });
    }
}

struct Eye {
    copy: IDXGIOutputDuplication,
}
impl Eye {
    /// The main screen, asked of the graphics card it hangs on.
    fn open() -> Result<Eye> {
        unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1()?;
            let mut found = None;
            for a in 0.. {
                let Ok(adapter) = factory.EnumAdapters1(a) else { break };
                for o in 0.. {
                    let Ok(output) = adapter.EnumOutputs(o) else { break };
                    let r = output.GetDesc()?.DesktopCoordinates;
                    let main = r.left == 0 && r.top == 0;
                    if main || found.is_none() {
                        found = Some((adapter.clone(), output));
                    }
                    if main {
                        break;
                    }
                }
            }
            let (adapter, output) = found.ok_or_else(|| windows::core::Error::from(DXGI_ERROR_NOT_FOUND))?;
            let mut device = None;
            D3D11CreateDevice(&adapter, D3D_DRIVER_TYPE_UNKNOWN, Default::default(), Default::default(), None, D3D11_SDK_VERSION, Some(&mut device), None, None)?;
            let device = device.ok_or_else(|| windows::core::Error::from(DXGI_ERROR_NOT_FOUND))?;
            Ok(Eye { copy: output.cast::<IDXGIOutput1>()?.DuplicateOutput(&device)? })
        }
    }
    fn watch(&self) {
        let (mut count, mut since) = (0u32, Instant::now());
        let mut held = false;
        // The first number comes sooner, so that it is there when a game comes back.
        let mut enough = 0.2;
        while WANTED.load(SeqCst) {
            // Windows goes on counting while a picture is held, and copies nothing meanwhile. So it is given back late.
            std::thread::sleep(Duration::from_millis(100));
            let mut info = DXGI_OUTDUPL_FRAME_INFO::default();
            let mut picture = None;
            let r = unsafe {
                if std::mem::take(&mut held) && self.copy.ReleaseFrame().is_err() {
                    return;
                }
                self.copy.AcquireNextFrame(0, &mut info, &mut picture)
            };
            match r {
                Ok(()) => {
                    held = true;
                    count += made(info.LastPresentTime, info.AccumulatedFrames);
                }
                Err(e) if e.code() == DXGI_ERROR_WAIT_TIMEOUT => {}
                Err(_) => return,
            }
            let secs = since.elapsed().as_secs_f32();
            if secs >= enough {
                enough = 1.0;
                NOW.store((count as f32 / secs).round() as i32, SeqCst);
                (count, since) = (0, Instant::now());
            }
        }
    }
}
/// A pointer that moved is not a new picture.
fn made(presented: i64, pictures: u32) -> u32 {
    if presented == 0 {
        0
    } else {
        pictures.max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_new_pictures_count() {
        assert_eq!(made(0, 0), 0);
        assert_eq!(made(0, 3), 0, "only the pointer moved");
        assert_eq!(made(77, 14), 14);
        assert_eq!(made(77, 0), 1);
    }
}
