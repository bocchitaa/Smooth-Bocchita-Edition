//! Settings. Each page is a list of rows; every change applies at once.
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::date::minutes;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::frames::Permission;
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Home => (g::HOME, tr("Home panel")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Bob => (g::MIC, "Bob"),
        Page::Feeds => (g::GLOBE, tr("Weather and calendars")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(8.0);
    ui.text(smooth_core::NAME, top, 12.5, 600, c.text);
    nav.cut_top(6.0);
    let bob = ui.st.bob != smooth_platform::bob::State::Missing;
    for x in Page::ALL.into_iter().filter(|x| bob || *x != Page::Bob) {
        let r = nav.cut_top(40.0).inset(0.0, 1.5);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    let quit = nav.cut_bottom(38.0);
    ui.button(quit, Some(g::POWER), tr("Quit"), Kind::Normal, Act::Quit).detail = tr("The Windows taskbar comes back at once").into();
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.text(page(p).1, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

struct List<'u, 'a, 'p> {
    ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        let w = items.iter().map(|i| self.ui.p.measure(i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let v: Vec<_> = items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect();
        let from = self.ui.out.spots.len();
        self.ui.segments(r, &v);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Clock and status"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network, and who uses it most"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Desktop => tr("Show desktop"),
        Island::Bob => "Bob",
        Island::Favourite => tr("App of your choice"),
        Island::Game => tr("Game mode"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::General => {
            l.section(tr("Basics"));
            l.pick(tr("Language"), "", picks!(cfg.general.language, general.language; tr("Automatic") => Lang::Auto, "English" => Lang::En, "Polski" => Lang::Pl));
            l.field(tr("What to call you"), "", Field::Name, st.user.split(' ').next().unwrap_or(""));
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, "24 h" => Clock::H24, "12 h" => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), tr("At once: also ends the wait Windows gives your other startup apps"), st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Taskbar guard"), tr("A second small process: brings the taskbar back after a crash. Counts from the next start"), cfg.general.guard, |c| c.general.guard ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides everything and lets go of the keyboard while a game is full screen"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
            game_mode(l);
            l.section(tr("Numbers over games"));
            l.toggle(tr("Show numbers over games"), tr("Bottom left. Not over exclusive full screen; use borderless there"), cfg.games.fps, |c| c.games.fps ^= true);
            if cfg.games.fps {
                let n = &cfg.games.numbers;
                l.toggle("FPS", "", n.fps, |c| c.games.numbers.fps ^= true);
                match smooth_platform::frames::permission() {
                    Permission::Ask if n.fps => l.button("FPS", tr("Windows needs your permission once to count the pictures of a game"), tr("Allow"), Act::AllowTraffic),
                    Permission::SignIn if n.fps => l.note(tr("Allowed. Sign out of Windows and in again once")),
                    _ => {}
                }
                // Graphics inside the processor are as warm as the processor.
                if !smooth_platform::sensors::built_in() {
                    l.toggle(tr("GPU temperature"), "", n.gpu_temp, |c| c.games.numbers.gpu_temp ^= true);
                }
                l.toggle(tr("GPU load"), "", n.gpu_load, |c| c.games.numbers.gpu_load ^= true);
                l.toggle(tr("Graphics memory (MEM)"), "", n.gpu_memory, |c| c.games.numbers.gpu_memory ^= true);
                l.toggle(tr("CPU temperature"), "", n.cpu_temp, |c| c.games.numbers.cpu_temp ^= true);
                l.toggle(tr("CPU load"), "", n.cpu_load, |c| c.games.numbers.cpu_load ^= true);
                l.toggle(tr("Memory (RAM)"), "", n.memory, |c| c.games.numbers.memory ^= true);
            }
        }
        Page::Look => {
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            accent(l);
            l.pick(
                tr("Start button"),
                "",
                picks!(cfg.look.start, look.start; tr("Four dots") => StartMark::Dots, tr("Flower") => StartMark::Flower, tr("Split flower") => StartMark::Petals, tr("Bricks") => StartMark::Bricks),
            );
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Scroll long titles"), "", cfg.look.marquee, |c| c.look.marquee ^= true);
            l.toggle(tr("Colour from the album cover"), "", cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.section(tr("Position"));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the edge of the screen to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            l.section(tr("Islands"));
            l.note(tr("Drag islands along the bar to arrange them."));
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            let bob = st.bob != smooth_platform::bob::State::Missing;
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && *i != Island::Tray && (bob || *i != Island::Bob)) {
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            if cfg.bar.order.contains(&Island::Favourite) {
                l.section(tr("App of your choice"));
                if !cfg.bar.favourite.is_empty() {
                    l.button(&st.app_name(&cfg.bar.favourite), tr("On the bar, left of the network"), tr("Remove"), Act::Set(Rc::new(|c| c.bar.favourite.clear())));
                }
                l.field(tr("Find an app"), tr("Or right-click any app on the bar"), Field::Favourite, tr("Type its name"));
                for a in st.matching_apps(st.draft(Field::Favourite)) {
                    let id = a.id.clone();
                    l.button(&a.name, "", tr("Choose"), Act::Set(Rc::new(move |c| c.bar.favourite = id.clone())));
                }
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Apps"));
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            if let Some(q) = l.row(tr("App icon size"), "", 250.0) {
                let size = cfg.bar.icon_size;
                let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
                let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
                l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, tr("App icon size"), Slide::IconSize);
                let color = l.ui.c.text;
                l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
            }
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Home => {
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Calendar"), "", cfg.home.calendar, |c| c.home.calendar ^= true);
            l.section(tr("Focus"));
            l.pick(tr("Length"), "", picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90));
        }
        Page::Search => {
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), tr("Uses the index Windows already keeps"), cfg.search.files, |c| c.search.files ^= true);
            l.section(tr("Start"));
            l.toggle(tr("Show recent files"), "", cfg.search.recent, |c| c.search.recent ^= true);
            l.toggle(tr("Show all apps"), tr("Without them only the pinned ones; search still finds everything"), cfg.search.all_apps, |c| c.search.all_apps ^= true);
            l.toggle(tr("Show Windows extras"), tr("Click to Do, Get Help, Event Viewer and the like, in Start and the search"), cfg.search.windows_extras, |c| c.search.windows_extras ^= true);
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 s" => 4, "6 s" => 6, "10 s" => 10, "20 s" => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section(tr("From other programs"));
            for id in &cfg.alerts.muted {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Muted"), tr("Unmute"), Act::Set(Rc::new(move |c| c.alerts.muted.retain(|x| *x != k))));
            }
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
            l.button(tr("Windows shows its own banners too"), tr("You can switch them off there"), tr("Open settings"), Act::Url("ms-settings:notifications".into()));
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            l.toggle(tr("Windows key"), tr("Start, Win+1–9, Win+A, Win+B, Win+S"), cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + A", tr("Quick settings")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Bob => {
            use smooth_platform::bob::State as Is;
            l.section(tr("Voice assistant"));
            match st.bob {
                Is::Missing => l.note(tr("Bob is not on this computer yet. He has a setup of his own.")),
                Is::Off => l.button(super::bar::bob_word(st), tr("He starts in the background"), tr("Start Bob"), Act::BobStart),
                _ => l.button(super::bar::bob_word(st), tr("Say “Hey Bob”, or click him on the bar"), tr("Stop Bob"), Act::BobStop),
            }
            if !matches!(st.bob, Is::Off | Is::Missing) {
                l.button(tr("Bob's settings"), tr("Microphone, voice, lists, and what you can say"), tr("Open"), Act::BobSettings);
            }
            l.section("Smooth");
            l.toggle(tr("Start him with Smooth"), tr("Off: he only comes when you click him, and takes no memory until then"), cfg.bob.with_smooth, |c| c.bob.with_smooth ^= true);
            let on = cfg.bar.order.contains(&Island::Bob);
            let put = move |c: &mut Config| {
                if on {
                    c.bar.order.retain(|x| *x != Island::Bob)
                } else {
                    let at = c.bar.order.iter().position(|x| *x == Island::Desktop).unwrap_or(c.bar.order.len());
                    c.bar.order.insert(at, Island::Bob)
                }
            };
            l.switch(tr("On the bar"), tr("His round button on the screen hides while he is there"), on, Act::Set(Rc::new(put)));
            l.note(tr("The dot on his button: grey while waking up, blue when ready, green while listening, orange while talking, red when something is wrong."));
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), tr("Weather comes from Open-Meteo once you choose one"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            for (i, u) in cfg.feeds.calendars.iter().enumerate() {
                l.button(
                    &short_url(u),
                    tr("Refreshes every half hour"),
                    tr("Remove"),
                    Act::Set(Rc::new(move |c| {
                        if i < c.feeds.calendars.len() {
                            c.feeds.calendars.remove(i);
                        }
                    })),
                );
            }
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, codes and clipboard live in one folder on this PC and are never sent anywhere."));
            l.toggle(tr("Remember what I copy"), tr("The list is encrypted for your account; pictures are ordinary files"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo) and calendars at the addresses you add. Web searches open in your browser."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::About => {
            l.section(smooth_core::NAME);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), smooth_core::VERSION);
            let last = || u.looked.map_or(String::new(), |t| format!("{} {}", tr("looked at"), st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("Smooth {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
            }
            l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Smooth Bocchita Edition, December 2026. Based on Smooth 0.5.0 by fursonek and on changes by Balbuties. It never replaces itself with the original."));
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit Smooth"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// Game mode: the switch, how its button looks, and which programs stay open.
fn game_mode(l: &mut List) {
    let st = l.ui.st;
    let games = &st.cfg.games;
    l.section(tr("Game mode"));
    l.switch(tr("Game mode"), tr("Closes background programs while a game runs, then brings them back"), games.mode, Act::GameMode);
    l.pick(tr("Its button"), "", picks!(games.icon, games.icon; tr("Pad") => GameIcon::Pad, tr("Memory") => GameIcon::Ram, tr("Arcade") => GameIcon::Arcade));
    let names = games.keep.iter().map(|n| program(n)).collect::<Vec<_>>().join(", ");
    let names = if names.is_empty() { tr("Nothing of your own yet") } else { &names };
    l.button(tr("Always stays open"), names, if st.more_stops { tr("Done") } else { tr("Change") }, Act::MoreStops);
    if !st.more_stops {
        return;
    }
    l.note(tr("Programs without an open window close when a game starts. Windows, game shops, voice chat, protection, drivers, downloads and whatever plays a sound stay by themselves."));
    for name in &games.keep {
        let own = name.clone();
        l.button(program(name), "", tr("Remove"), Act::Set(Rc::new(move |c| c.games.keep.retain(|x| *x != own))));
    }
    match &st.background {
        None => l.button(tr("What would close now"), tr("Looks for what runs in the background now"), tr("Look"), Act::LookBackground),
        Some(v) => {
            let mut none = true;
            for (name, memory) in v.iter().filter(|x| !games.keep.iter().any(|k| k.eq_ignore_ascii_case(&x.0))).take(16) {
                none = false;
                let own = name.clone();
                l.button(program(name), &bytes(*memory), tr("Keep open"), Act::Set(Rc::new(move |c| c.games.keep.push(own.clone()))));
            }
            if none {
                l.note(tr("Nothing that would close runs in the background."));
            }
        }
    }
}
/// What people call a program, from its file name.
fn program(file: &str) -> &str {
    match file.to_lowercase().as_str() {
        "msedge.exe" => "Microsoft Edge",
        "msedgewebview2.exe" => "msedgewebview2 (Windows search)",
        "phoneexperiencehost.exe" => "Phone Link",
        "crossdeviceservice.exe" => "Mobile devices",
        "widgetservice.exe" => "Widgets (service)",
        "ms-teams.exe" => "Microsoft Teams",
        "teams.exe" => "Microsoft Teams (classic)",
        "microsoftedgeupdate.exe" => "Edge updater",
        "googleupdate.exe" => "Google updater",
        "braveupdate.exe" => "Brave updater",
        "adobearm.exe" => "Adobe updater",
        "adobenotificationclient.exe" => "Adobe notifications",
        "ccxprocess.exe" => "Adobe Creative Cloud helper",
        _ => file.strip_suffix(".exe").unwrap_or(file),
    }
}

/// One card: a row of colours, and behind the arrow more of them and a place for any other.
fn accent(l: &mut List) {
    const FIRST: usize = 10;
    let choices = [
        "", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf", //
        "#38bdf8", "#4f7cff", "#e879f9", "#ef4444", "#ff7f6a", "#d4a72c", "#a3e635", "#f5f5f5",
    ];
    let st = l.ui.st;
    let (cur, open) = (st.cfg.look.accent.clone(), st.more_accents);
    let card = l.a.cut_top(if open { 104.0 } else { 62.0 }).inset(0.0, 3.0);
    if l.dry {
        return;
    }
    let c = l.ui.c;
    l.ui.p.fill(card, ROW_RADIUS, c.card);
    let q = card.inset(ROW_PAD, 0.0);
    l.ui.text(tr("Accent"), rect(q.x, q.y + 9.0, 210.0, 20.0), 13.5, 400, c.text);
    l.ui.text(tr("Automatic follows the wallpaper"), rect(q.x, q.y + 29.0, 210.0, 18.0), 12.0, 400, c.faint);
    let arrow = rect(q.right() - 26.0, q.y + 15.0, 26.0, 26.0);
    l.ui.icon_button(arrow, if open { g::UP } else { g::DOWN }, if open { tr("Fewer colours") } else { tr("More colours") }, Act::MoreAccents);
    if !open && !choices[..FIRST].contains(&cur.as_str()) {
        // The one in use is behind the arrow.
        l.ui.p.ring(arrow.cx(), arrow.cy(), 12.6, 1.8, 1.0, c.accent, c.accent);
    }
    if open {
        l.ui.field(rect(q.x, q.y + 56.0, 200.0, 32.0), Field::Accent, tr("Your own, like #ff8800"), None, 13.0);
        if let Some(s) = l.ui.out.spots.last_mut() {
            s.detail = tr("Accent").into();
        }
    }
    for (i, hex) in choices.iter().enumerate().take(if open { choices.len() } else { FIRST }) {
        let r = rect(q.right() - 340.0 + 31.0 * (i % FIRST) as f32, q.y + 15.0 + 40.0 * (i / FIRST) as f32, 26.0, 26.0);
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(st.accent);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
