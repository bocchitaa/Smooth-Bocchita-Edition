//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod calc;
pub mod codes;
pub mod config;
pub mod date;
pub mod edit;
pub mod feeds;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod quickadd;
pub mod release;
pub mod removal;
pub mod search;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod toast;
pub mod tray_menu;

pub use smooth_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Smooth";
/// The version of this edition, as people see it.
pub const VERSION: &str = "v1";
/// What people see. The other one stays in paths and the registry, so that an update finds what was there.
pub const NAME: &str = "Smooth Bocchita Edition";
