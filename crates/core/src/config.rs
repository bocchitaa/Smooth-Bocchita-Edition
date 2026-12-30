//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(
    /// What the button of game mode looks like.
    GameIcon { Pad, Ram, Arcade }
);
choice!(
    /// The mark of the Start button.
    StartMark { Dots, Flower, Petals, Bricks }
);
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, En, Pl });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Wallpaper,
    Tray,
    Desktop,
    /// Bob, the voice assistant.
    Bob,
    /// One app of the user's choice.
    Favourite,
    /// The switch of game mode.
    Game,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Wallpaper,
        Island::Tray,
        Island::Favourite,
        Island::Game,
        Island::Bob,
        Island::Desktop,
    ];
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub bob: BobCfg,
    pub wallpaper: WallpaperCfg,
}

/// Which pictures the wallpaper panel offers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WallpaperCfg {
    /// Only the pictures in this folder. Empty: the usual places.
    pub folder: String,
    /// Where screenshots are. Empty: Pictures\\Screenshots.
    pub shots: String,
    /// The panel shows the screenshots.
    pub show_shots: bool,
}

/// Bob, the voice assistant. The rest of his settings are his own.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BobCfg {
    /// He starts and closes with Smooth. Off: he comes when he is called.
    pub with_smooth: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
    /// A second, tiny process brings the Windows taskbar back if this one crashes or is ended.
    pub guard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub start: StartMark,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    /// The app of `Island::Favourite`; empty until one is chosen.
    pub favourite: String,
}

impl Bar {
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    pub calendar: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    pub recent: bool,
    /// Every app below the pins in Start; without it the search still finds them.
    pub all_apps: bool,
    /// Also the parts of Windows few people look for, such as Click to Do.
    pub windows_extras: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    /// The numbers in a corner over a game.
    pub fps: bool,
    pub exes: Vec<String>,
    pub numbers: Numbers,
    /// Game mode: programs that only wait in the background close while a game runs.
    pub mode: bool,
    pub icon: GameIcon,
    /// The ones that stay all the same: file names, such as `Notes.exe`.
    pub keep: Vec<String>,
}
/// Which of the numbers over a game are wanted.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Numbers {
    pub fps: bool,
    pub gpu_temp: bool,
    pub gpu_load: bool,
    pub gpu_memory: bool,
    pub cpu_temp: bool,
    pub cpu_load: bool,
    pub memory: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
#[derive(Default)]
pub struct Feeds {
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::Auto,
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: false,
            guard: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Dark,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            start: StartMark::Dots,
            style: MotionStyle::Springy,
            speed: MotionSpeed::Snappy,
            marquee: true,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Favourite, Game, Network, Memory, Cpu, Status, Pill, Apps, Bob, Desktop],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            favourite: String::new(),
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, calendar: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, recent: true, all_apps: true, windows_extras: false }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, fps: true, exes: vec![], numbers: Numbers::default(), mode: false, icon: GameIcon::Pad, keep: vec![] }
    }
}
impl Default for Numbers {
    fn default() -> Self {
        Self { fps: true, gpu_temp: true, gpu_load: true, gpu_memory: true, cpu_temp: true, cpu_load: true, memory: true }
    }
}

impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(mut t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        // Buttons that no longer exist must not cost the order of the others.
        if let Some(order) = t.get_mut("bar").and_then(|b| b.get_mut("order")).and_then(|o| o.as_array_mut()) {
            order.retain(|i| i.clone().try_into::<Island>().is_ok());
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            bob: section(&t, "bob"),
            wallpaper: section(&t, "wallpaper"),
        };
        c.repair();
        c
    }
    pub fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        for (must, at) in [(Island::Pill, self.bar.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.bar.order.contains(&must) {
                self.bar.order.insert(at.min(self.bar.order.len()), must);
            }
        }
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    /// The bar of the original Smooth, or of the first copies of this edition, becomes ours if nobody changed it.
    /// `true` when it did.
    pub fn leave_original_bar(&mut self) -> bool {
        use Island::*;
        let original = [&[Disk, Memory, Cpu, Status, Pill, Apps][..], &[Disk, Memory, Cpu, Status, Pill, Apps, Desktop]].contains(&&self.bar.order[..]);
        if original {
            self.bar.order = Bar::default().order;
        }
        original
    }
    /// Bars from before the newest islands get them once: the app left of the network, Bob left of
    /// "Show desktop". Whoever takes them off again keeps it that way.
    pub fn add_new_islands(&mut self) {
        let o = &mut self.bar.order;
        let mut put = |i: Island, before: Island, other: usize| {
            if !o.contains(&i) {
                let at = o.iter().position(|x| *x == before).unwrap_or(other.min(o.len()));
                o.insert(at, i);
            }
        };
        put(Island::Favourite, Island::Network, 0);
        put(Island::Bob, Island::Desktop, usize::MAX);
    }
    /// The button of game mode comes once too, right of the app of the user's choice.
    pub fn add_game_button(&mut self) {
        let o = &mut self.bar.order;
        if !o.contains(&Island::Game) {
            o.insert(o.iter().position(|x| *x == Island::Favourite).map_or(0, |i| i + 1), Island::Game);
        }
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn the_original_bar_gives_way_but_a_chosen_one_stays() {
        let ours = Config::default().bar.order;
        assert_eq!((ours.first(), ours.last()), (Some(&Island::Favourite), Some(&Island::Desktop)));
        assert!(!ours.contains(&Island::Disk));
        for last in ["ai", "desktop"] {
            let mut c = Config::parse(&format!("[bar]\norder = [\"disk\", \"memory\", \"cpu\", \"status\", \"pill\", \"apps\", \"{last}\"]"));
            assert!(c.leave_original_bar());
            assert_eq!(c.bar.order, ours);
        }
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\", \"ai\", \"fps\", \"wallpaper\"]");
        assert!(!c.leave_original_bar());
        assert_eq!(c.bar.order, [Island::Status, Island::Pill, Island::Apps, Island::Wallpaper], "what is gone leaves the rest alone");
    }

    #[test]
    fn an_older_bar_gets_the_new_islands_once_and_in_place() {
        use Island::*;
        let mut c = Config::parse("[bar]\norder = [\"network\", \"memory\", \"cpu\", \"status\", \"pill\", \"apps\", \"desktop\"]");
        c.add_new_islands();
        assert_eq!(c.bar.order, [Favourite, Network, Memory, Cpu, Status, Pill, Apps, Bob, Desktop]);
        c.add_new_islands();
        c.add_game_button();
        c.add_game_button();
        assert_eq!(c.bar.order, Bar::default().order);
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        c.add_new_islands();
        assert_eq!(c.bar.order, [Favourite, Status, Pill, Apps, Bob]);
    }

    #[test]
    fn game_mode_is_off_until_wanted_and_remembers_what_stays() {
        let mut c = Config::parse("[games]\nfps = false\nstops = [\"old.exe\"]");
        assert!(!c.games.mode && !c.games.fps && c.games.keep.is_empty());
        (c.games.mode, c.games.icon) = (true, GameIcon::Arcade);
        c.games.keep = vec!["mine.exe".into()];
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()).games, c.games);
    }

    #[test]
    fn bob_stays_away_unless_told_otherwise() {
        assert!(!Config::parse("[look]\ntint = 0.5").bob.with_smooth);
        assert!(!Config::parse("[bob]\ntogether = true").bob.with_smooth, "what earlier versions did by themselves");
        let c = Config::parse("[bob]\nwith_smooth = true");
        assert!(c.bob.with_smooth);
        assert!(Config::parse(&toml::to_string_pretty(&c).unwrap()).bob.with_smooth);
    }

    #[test]
    fn wallpaper_folder_and_guard() {
        let old = Config::parse("[general]\nupdates = false");
        assert!(old.general.guard && old.wallpaper.folder.is_empty());
        let mut c = Config::parse("[general]\nguard = false\n[wallpaper]\nfolder = 'D:\\Anime walls'");
        assert!(!c.general.guard);
        c = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert_eq!((c.general.guard, c.wallpaper.folder.as_str()), (false, r"D:\Anime walls"));
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
