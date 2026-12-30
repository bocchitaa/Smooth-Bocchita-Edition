//! The desktop picture: which it is, what it looks like, and changing it.
use crate::image::{self, Pixels};
use crate::util::take;
use windows::core::*;
use windows::Win32::Foundation::RECT;
use windows::Win32::System::Com::*;
use windows::Win32::UI::Shell::*;

fn desktop() -> Result<IDesktopWallpaper> {
    unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }
}

/// The picture shown at a point of the desktop, or a plain colour if there is none.
pub enum Picture {
    File(String),
    Colour(u8, u8, u8),
}
pub fn current(x: i32, y: i32) -> Picture {
    let read = || -> Result<Picture> {
        unsafe {
            let d = desktop()?;
            let mut path = String::new();
            for i in 0..d.GetMonitorDevicePathCount()? {
                let m = d.GetMonitorDevicePathAt(i)?;
                let r: RECT = d.GetMonitorRECT(PCWSTR(m.0)).unwrap_or_default();
                let here = x >= r.left && x < r.right && y >= r.top && y < r.bottom;
                let p = if here { d.GetWallpaper(PCWSTR(m.0)).map(take).unwrap_or_default() } else { String::new() };
                CoTaskMemFree(Some(m.0 as _));
                if here {
                    path = p;
                    break;
                }
            }
            if path.is_empty() {
                path = d.GetWallpaper(PCWSTR::null()).map(take).unwrap_or_default();
            }
            if !path.is_empty() && std::path::Path::new(&path).is_file() {
                return Ok(Picture::File(path));
            }
            // Live wallpapers leave a copy of a frame here, and so does Windows itself.
            if let Some(a) = std::env::var_os("APPDATA") {
                let p = std::path::Path::new(&a).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
                if !path.is_empty() && p.is_file() {
                    return Ok(Picture::File(p.to_string_lossy().into_owned()));
                }
            }
            let c = d.GetBackgroundColor()?.0;
            Ok(Picture::Colour(c as u8, (c >> 8) as u8, (c >> 16) as u8))
        }
    };
    read().unwrap_or(Picture::Colour(20, 22, 30))
}

/// The desktop at `w`×`h`, cropped the way Windows fills the screen.
pub fn pixels(p: &Picture, w: u32, h: u32) -> Pixels {
    let plain = |r: u8, g: u8, b: u8| Pixels { w, h, bgra: [b, g, r, 255].repeat((w * h) as usize) };
    match p {
        Picture::Colour(r, g, b) => plain(*r, *g, *b),
        Picture::File(f) => match image::load(f, w.max(h) * 2) {
            Ok(i) => crop(&i, w, h),
            Err(_) => plain(20, 22, 30),
        },
    }
}
fn crop(i: &Pixels, w: u32, h: u32) -> Pixels {
    let k = (w as f32 / i.w as f32).max(h as f32 / i.h as f32);
    let (sw, sh) = ((w as f32 / k) as u32, (h as f32 / k) as u32);
    let (x, y) = ((i.w - sw.min(i.w)) / 2, (i.h - sh.min(i.h)) / 2);
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for r in 0..h {
        let sy = (y + (r as f32 / k) as u32).min(i.h - 1);
        for c in 0..w {
            let sx = (x + (c as f32 / k) as u32).min(i.w - 1);
            let at = ((sy * i.w + sx) * 4) as usize;
            out.extend_from_slice(&i.bgra[at..at + 4]);
        }
    }
    Pixels { w, h, bgra: out }
}

pub fn set(path: &str) -> bool {
    unsafe { desktop().and_then(|d| d.SetWallpaper(PCWSTR::null(), &HSTRING::from(path))).is_ok() }
}

/// Pictures to choose from. With a `folder` of one's own: what is in there, the newest first. Without one: next to the
/// current picture, in Pictures\Wallpapers, and the ones that come with Windows, but no screenshots.
pub fn choices(folder: &str, max: usize) -> Vec<String> {
    if !folder.is_empty() {
        let mut all: Vec<_> = pictures(std::path::Path::new(folder)).into_iter().map(|p| (std::fs::metadata(&p).and_then(|m| m.modified()).ok(), p)).collect();
        all.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        return all.into_iter().take(max).map(|(_, p)| p).collect();
    }
    let mut dirs = vec![];
    if let Picture::File(f) = current(0, 0) {
        dirs.extend(std::path::Path::new(&f).parent().filter(|p| !p.ends_with("Themes")).map(|p| p.to_path_buf()));
    }
    if let Some(h) = std::env::var_os("USERPROFILE") {
        dirs.push(std::path::Path::new(&h).join(r"Pictures\Wallpapers"));
    }
    if let Some(w) = std::env::var_os("WINDIR") {
        let web = std::path::Path::new(&w).join(r"Web\Wallpaper");
        dirs.extend(std::fs::read_dir(web).into_iter().flatten().flatten().map(|d| d.path()));
    }
    let mut out: Vec<String> = vec![];
    for d in dirs {
        for p in pictures(&d) {
            if !screenshot(&p) && !out.contains(&p) {
                out.push(p);
            }
        }
    }
    out.truncate(max);
    out
}
/// Where screenshots are: the folder chosen, or the one Windows uses, also when OneDrive has moved it.
pub fn shots_folder(chosen: &str) -> String {
    if !chosen.is_empty() {
        return chosen.into();
    }
    let known = unsafe { SHGetKnownFolderPath(&FOLDERID_Screenshots, KF_FLAG_DEFAULT, None).map(take).ok() };
    known.unwrap_or_else(|| std::path::Path::new(&std::env::var_os("USERPROFILE").unwrap_or_default()).join(r"Pictures\Screenshots").to_string_lossy().into_owned())
}
/// The pictures in a folder, by name.
fn pictures(dir: &std::path::Path) -> Vec<String> {
    let mut v: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|e| ["jpg", "jpeg", "png", "bmp", "webp", "jxl"].contains(&e.to_string_lossy().to_lowercase().as_str())))
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    v.sort();
    v
}
/// By its name, or by the folder it is in. Bob calls his `shot_…`.
fn screenshot(path: &str) -> bool {
    let low = path.to_lowercase();
    let mut parts = low.rsplit(['\\', '/']);
    let name = parts.next().unwrap_or("");
    name.starts_with("screenshot") || name.starts_with("shot_") || parts.next().is_some_and(|d| d.starts_with("screenshot"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn screenshots_are_told_apart() {
        for p in [r"C:\Users\a\Pictures\Screenshots\1.png", r"C:\a\Screenshot 2026-12-27 224604.png", r"C:\Pictures\BOB\shot_20261227_224604.png"] {
            assert!(screenshot(p), "{p}");
        }
        assert!(!screenshot(r"C:\Users\a\Pictures\Wallpapers\sunset.jpg"));
    }
    #[test]
    fn only_the_chosen_folder_newest_first() {
        let dir = std::env::temp_dir().join(format!("smooth-walls-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("inner")).unwrap();
        for (i, n) in ["b.jpg", "a.PNG", "notes.txt", "Screenshot 1.png"].iter().enumerate() {
            let f = std::fs::File::create(dir.join(n)).unwrap();
            f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(1000 + i as u64)).unwrap();
        }
        let names: Vec<_> = choices(&dir.to_string_lossy(), 9).iter().map(|p| p.rsplit(['\\', '/']).next().unwrap().to_string()).collect();
        // A folder somebody chose is shown as it is, screenshots too.
        assert_eq!(names, ["Screenshot 1.png", "a.PNG", "b.jpg"]);
        assert_eq!(choices(&dir.to_string_lossy(), 1).len(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
