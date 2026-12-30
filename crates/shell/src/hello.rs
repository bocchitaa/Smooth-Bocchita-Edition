//! What this edition does the first time it starts: a message, and its own bar for
//! those who come from a copy that still had the original one.
use crate::app::file;
use smooth_core::config::Config;
use smooth_platform::util;
use windows::core::w;
use windows::Win32::UI::WindowsAndMessaging::*;

/// The message itself. Returns when it is closed.
pub fn show() {
    unsafe {
        MessageBoxW(
            None,
            w!("Welcome to Smooth.\n\nThe bar takes the place of your taskbar while it runs.\nTo get the old one back: Settings > Quit."),
            w!("Smooth"),
            MB_OK | MB_SETFOREGROUND | MB_TOPMOST,
        );
    }
}

/// Each of the two happens once for a data folder, before the settings are read.
pub fn first() {
    if std::env::var_os("SMOOTH_TEST").is_some() {
        return;
    }
    let _ = std::fs::create_dir_all(util::data_dir());
    let once = |name: &str, act: fn()| {
        let mark = file(name);
        if !mark.exists() {
            act();
            let _ = std::fs::write(mark, "done");
        }
    };
    once("hello.txt", show);
    once("layout-2.txt", || {
        let path = file("config.toml");
        if path.exists() {
            let mut c = Config::load(&path);
            if c.leave_original_bar() {
                let _ = c.save(&path);
            }
        }
    });
    // The first start of this version: the new islands, and no more waiting for those who start with Windows.
    once("layout-3.txt", || {
        let path = file("config.toml");
        if path.exists() {
            let mut c = Config::load(&path);
            c.add_new_islands();
            let _ = c.save(&path);
        }
        if crate::install::autostart() {
            crate::install::no_waiting(true);
        }
    });
    once("layout-4.txt", || {
        let path = file("config.toml");
        if path.exists() {
            let mut c = Config::load(&path);
            c.add_game_button();
            let _ = c.save(&path);
        }
    });
}
