//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::welcome::mark;
use crate::jobs::{Asked, Claude, Service};
use crate::state::*;
use crate::ui::*;
use smooth_compose::Bitmap;
use smooth_core::color::Color;
use smooth_core::config::*;
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
pub const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::SUN, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Areas => (g::BRUSH, tr("Areas of the bar")),
        Page::Home => (g::HOME, tr("Dynamic pill")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, tr("AI limits")),
        Page::Models => (g::ROBOT, tr("AI models")),
        Page::Own => (g::ADD, tr("Your own pills")),
        Page::Modes => (g::WINDOW, tr("Modes")),
        Page::Feeds => (g::GLOBE, tr("Weather and accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::Advanced => (g::CODE, tr("Advanced")),
        Page::About => (g::INFO, tr("About")),
    }
}

/// Its size on a screen of `w`×`h`.
pub fn fit(w: f32, h: f32) -> (f32, f32) {
    (W.min(w - 24.0), H.min(h - 90.0))
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(6.0);
    let line = (nav.h / Page::ALL.len() as f32).min(40.0);
    for x in Page::ALL {
        let r = nav.cut_top(line).inset(0.0, 1.5);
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

pub struct List<'u, 'a, 'p> {
    pub ui: &'u mut Ui<'a, 'p>,
    pub a: Rect,
    pub dry: bool,
}

/// Sizes to choose from.
fn percent_name(k: f32) -> &'static str {
    ["70%", "80%", "90%", "100%", "110%", "125%"][[0.75, 0.85, 0.95, 1.05, 1.2].iter().filter(|x| k > **x).count()]
}
pub type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    pub fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    pub fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    pub fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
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
    pub fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    pub fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    pub fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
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
    pub fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    pub fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    /// Room for something of its own; `None` while only measuring.
    pub fn block(&mut self, h: f32) -> Option<Rect> {
        let r = self.a.cut_top(h);
        (!self.dry).then_some(r)
    }
    /// A field for something long.
    pub fn wide_field(&mut self, title: &str, f: Field, hint: &str) {
        let Some(r) = self.block(56.0) else { return };
        let c = self.ui.c;
        let r = r.inset(0.0, 3.0);
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let mut q = r.inset(ROW_PAD, 0.0);
        self.ui.text(title, q.cut_left(170.0), 13.5, 400, c.text);
        self.ui.field(rect(q.x, q.cy() - 17.0, q.w, 34.0), f, hint, None, 13.0);
        if let Some(s) = self.ui.out.spots.last_mut() {
            s.detail = title.into();
        }
    }
    pub fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

const ARGUS: &str = "Ray-lea.Argus";
/// A service whose program is asked in the background, and what is left to do for it.
fn service(l: &mut List, s: Service) {
    let st = l.ui.st;
    let on = s.on(&st.cfg.ai);
    let how = st.found.asked.iter().find(|a| a.0 == s).map(|a| a.1);
    let sub = match (on, how) {
        (false, _) => tr("Asks its program in the background, without a window"),
        (true, None) => tr("Looking…"),
        (true, Some(Asked::Missing)) => tr("Its program is not on this PC yet"),
        (true, Some(Asked::Silent)) => tr("Not signed in yet, once is enough"),
        (true, Some(Asked::Strange)) => tr("Signed in, but it tells no limits. They come with a paid plan"),
        (true, Some(Asked::Known)) => tr("Connected: asks every 10 minutes"),
    };
    let flip = match s {
        Service::Claude => |c: &mut Config| c.ai.claude ^= true,
        Service::Grok => |c: &mut Config| c.ai.grok ^= true,
        Service::Antigravity => |c: &mut Config| c.ai.antigravity ^= true,
    };
    l.toggle(s.name(), sub, on, flip);
    if on && how == Some(Asked::Missing) {
        let sub = if s == Service::Claude { tr("Claude Code, by Anthropic. The desktop app does not tell its limits itself") } else { tr("The official one, with winget") };
        get(l, &format!("{} {}", tr("Install the program of"), s.name()), sub, s.package(), tr("Install"), Act::Install(s.package()));
    } else if on && how == Some(Asked::Silent) {
        let sub = if s == Service::Antigravity { tr("A window opens. Sign in with Google there, then close it") } else { tr("A window opens, then your browser. Smooth sees no password") };
        get(l, &format!("{} {}", tr("Sign in to"), s.name()), sub, s.package(), tr("Sign in"), Act::LogIn(s));
    }
}
/// A button for something that takes a while in another window, and may go wrong.
fn get(l: &mut List, title: &str, sub: &str, package: &str, label: &str, act: Act) {
    match l.ui.st.getting.get(package) {
        Some(None) => l.button(title, tr("Go on in the window that opened…"), "…", Act::None),
        Some(Some(e)) => l.button(title, e, tr("Try again"), act),
        None => l.button(title, sub, label, act),
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

pub fn island_name(st: &State, i: Island) -> &str {
    match i {
        Island::Model => tr("Local model"),
        Island::Chat => tr("Chat with a model"),
        Island::Weather => tr("Weather"),
        Island::Own(id) => super::making::find(st, id).map_or("", |o| &o.name),
        Island::Status => tr("System tray"),
        Island::Pill => tr("Dynamic pill"),
        Island::Apps => tr("Pinned apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::Folders => tr("Folder shortcuts"),
        Island::Tray => tr("System tray shortcuts"),
        Island::Padding(_) => tr("Padding"),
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
            // With a single screen the size above says it all.
            for m in st.monitors.iter().filter(|_| st.monitors.len() > 1) {
                let now = cfg.general.screens.get(&m.key).copied().unwrap_or(1.0);
                let to = |k: f32| -> Change {
                    let key = m.key.clone();
                    Rc::new(move |c: &mut Config| {
                        c.general.screens.insert(key.clone(), k);
                    })
                };
                let title = tr("Size on screen {}").replace("{}", m.name.trim_start_matches(|c: char| !c.is_ascii_digit()));
                let sub = format!("{} × {}{}", m.w, m.h, if m.primary { format!(", {}", tr("main screen")) } else { String::new() });
                l.pick(&title, &sub, &[0.7, 0.8, 0.9, 1.0, 1.1, 1.25].map(|k| (percent_name(k), (now - k).abs() < 0.001, to(k))));
            }
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, "24 h" => Clock::H24, "12 h" => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides everything and lets go of the keyboard while a game is full screen"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
            match crate::search::argus(st) {
                Some(_) => l.toggle(tr("Argus as the Task Manager"), tr("Opens it wherever Smooth offers the Task Manager"), cfg.general.argus, |c| c.general.argus ^= true),
                None => get(l, tr("Argus as the Task Manager"), tr("A free program by others, with history and temperatures. winget installs it"), ARGUS, tr("Install"), Act::Install(ARGUS)),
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
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            super::making::themes(l);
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
            let (low, tall) = Bar::HEIGHTS;
            if let Some(q) = l.row(tr("Height"), &format!("{} px. {}", cfg.bar.height, tr("Lower: the space goes first, then the icons shrink")), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.bar.height - low) / (tall - low), None, tr("Height"), Slide::Height);
            }
            l.toggle(tr("Full background"), tr("One strip behind the whole bar"), cfg.bar.full, |c| c.bar.full ^= true);
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens && st.monitors.len() > 1 {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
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
            super::areas::arrange(l);
        }
        Page::Areas => super::areas::areas(l),
        Page::Models => super::models::rows(l),
        Page::Own => super::making::pills(l),
        Page::Modes => super::making::modes(l),
        Page::Home => {
            l.section(tr("When nothing is going on"));
            l.pick(
                tr("The pill says"),
                tr("Next: an event or to-do"),
                picks!(cfg.home.idle, home.idle; tr("Up next") => Idle::Useful, tr("Ask") => Idle::Ask, tr("Date") => Idle::Date, tr("Greeting") => Idle::Greeting, tr("Custom") => Idle::Words),
            );
            if cfg.home.idle == Idle::Words {
                l.field(tr("Own words"), "", Field::Idle, tr("Anything you like"));
            }
            l.section(tr("What the pill opens"));
            l.toggle(tr("Music"), "", cfg.home.media, |c| c.home.media ^= true);
            l.toggle(tr("Timer and focus"), "", cfg.home.timer, |c| c.home.timer ^= true);
            l.toggle(tr("Stash"), tr("Remembers what you copied"), cfg.home.stash, |c| c.home.stash ^= true);
            l.toggle(tr("To do"), "", cfg.home.todo, |c| c.home.todo ^= true);
            l.toggle(tr("Notifications"), "", cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Ask a model"), tr("A field at the bottom, ready to type in"), cfg.home.ask, |c| c.home.ask ^= true);
            l.section(tr("Morning"));
            l.toggle(tr("Offer my day every morning"), tr("Weather, calendar and to-dos in a few lines, the first time you are here"), cfg.home.brief, |c| c.home.brief ^= true);
            l.button(tr("My day"), tr("Also in Start: type “my day”"), tr("Show"), Act::Ask(About::Brief));
            l.section(tr("Focus"));
            l.pick(
                tr("Focus timer"),
                tr("How many minutes the Focus button counts down"),
                picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90),
            );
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
            if cfg.search.all_apps {
                l.pick(tr("They look like"), tr("The list has the folders Windows has"), picks!(cfg.search.list, search.list; tr("A list") => true, tr("Tiles") => false));
                l.toggle(tr("Only useful apps"), tr("Puts away Windows tools, helpers and what lies unused for a month"), cfg.search.useful, |c| c.search.useful ^= true);
            }
            if cfg.search.all_apps && cfg.search.useful {
                match cfg.models.chosen() {
                    Some(m) => {
                        let sub = match &st.start_said {
                            _ if st.start_sorting => tr("Asking… a model on your own PC can take some minutes").to_string(),
                            Some(s) => s.clone(),
                            None => format!("{} {}", tr("It only gets the names of your apps."), crate::ask::whom(m)),
                        };
                        let busy = st.start_sorting;
                        l.button(&format!("{} {}", tr("Sort with"), m.name), &sub, if busy { "…" } else { tr("Sort") }, if busy { Act::None } else { Act::StartSort });
                    }
                    None => l.button(tr("Sort with AI"), tr("A model can put away more. Add one first; it can run on this PC"), tr("AI models"), Act::Open(What::Settings(Page::Models))),
                }
                let n = cfg.search.hidden.len() + cfg.search.shown.len();
                if n > 0 {
                    let sub = plural(
                        n as u64,
                        "app put away or brought back",
                        "apps put away or brought back",
                        ["aplikacja schowana lub przywrócona", "aplikacje schowane lub przywrócone", "aplikacji schowanych lub przywróconych"],
                    );
                    let clear = |c: &mut Config| (c.search.hidden, c.search.shown) = Default::default();
                    l.button(tr("Your own choices"), &sub, tr("Forget"), Act::Set(Rc::new(clear)));
                }
                l.note(tr("A right click on an app in Start puts it away or brings it back."));
            }
            l.section(tr("Right click on the Start button"));
            for (id, name, ..) in crate::search::TOOLS {
                let on = cfg.search.start_menu.iter().any(|m| m == id);
                let change = move |c: &mut Config| if on { c.search.start_menu.retain(|m| m != id) } else { c.search.start_menu.push(id.to_string()) };
                l.switch(tr(name), "", on, Act::Set(Rc::new(change)));
            }
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(tr("Notifications"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the dynamic pill"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; "4 s" => 4, "6 s" => 6, "10 s" => 10, "20 s" => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { tr("The pill tells, a click opens the thread") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed, tr("Also when done") => Agents::All),
            );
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
        Page::Ai => {
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            for s in Service::ALL {
                service(l, s);
            }
            if cfg.ai.claude || cfg.ai.grok || cfg.ai.antigravity {
                l.note(tr("Smooth starts each program without a window every 10 minutes and asks for its limits. That uses up nothing, and only the program itself knows your account."));
            }
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            if st.claude_ready {
                let sub = match st.found.claude {
                    Claude::Known => tr("Connected: limits update while you use it"),
                    Claude::Quiet => tr("Waiting: ask it something in a terminal"),
                    Claude::Bare => tr("It answers, but tells no limits"),
                };
                l.row(tr("Claude Code in a terminal"), sub, 0.0);
            } else {
                l.button(tr("Claude Code in a terminal"), tr("Only if you use it there: also reads its status line"), tr("Connect"), Act::ClaudeSetup);
            }
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits", ["konto z limitami", "konta z limitami", "kont z limitami"]),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.show(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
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
            l.section("Google Calendar");
            l.note(tr("Open the settings of Google Calendar, click your calendar on the left, copy the “Secret address in iCal format” at the bottom, and paste it above."));
            l.button(tr("Settings of Google Calendar"), "calendar.google.com", tr("Open"), Act::Url("https://calendar.google.com/calendar/u/0/r/settings".into()));
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr(
                "There is no account and no tracking. Notes, codes, clipboard, screen time and conversations live in one folder on this PC. They go nowhere, unless you ask a model about them.",
            ));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(tr("GitHub is asked for new versions, unless you switch that off. The rest only if you switch it on: weather (Open-Meteo), calendars at the addresses you add, public contributions from GitHub, the AI models you add, when you press a button that asks them, the programs of Claude, Grok and Antigravity, which ask their makers for your limits, and the addresses of your own pills. Web searches open in your browser."));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::Advanced => {
            l.section(tr("Working with other programs"));
            let g = &cfg.general;
            let what = if g.media_keys { tr("While the bridge runs, the volume keys only show its overall volume") } else { tr("Needs “Volume keys”, under Shortcuts") };
            l.toggle("James Sonar Bridge Volume Replacement", what, g.sonar_bridge, |c| c.general.sonar_bridge ^= true);
        }
        Page::About => {
            l.section(smooth_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            let last = || u.looked.map_or(String::new(), |t| format!("{} {}", tr("looked at"), st.clock(minutes(t))));
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("Smooth {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) if u.looked.is_some() => l.button(&title, &format!("{} · {}", tr("This is the newest version"), last()), tr("Look again"), Act::LookForUpdate),
                (Stage::Rest, None) => l.button(&title, "", tr("Look for a new one"), Act::LookForUpdate),
            }
            if let Some(d) = crate::update::built() {
                l.row(tr("Last updated"), &day(d), 0.0);
            }
            match (u.new_base(), &u.base) {
                (Some(b), _) => {
                    let out = b.out.map_or(String::new(), |d| format!("{}. ", day(d)));
                    l.button(&tr("Base build updated: {}").replace("{}", &b.version.to_string()), &format!("{out}{}", tr(LATER)), tr("See what is new"), Act::Url(b.page.clone()));
                }
                (None, known) => {
                    let title = tr("Base build: {}").replace("{}", &Version::own().base().to_string());
                    l.row(&title, if known.is_some() { tr("The newest one of the original") } else { tr("The original this fork is built on") }, 0.0);
                }
            }
            l.toggle(tr("Look for new versions"), tr("Asks GitHub a few times a day; nothing is installed by itself"), cfg.general.updates, |c| c.general.updates ^= true);
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

fn day(d: Date) -> String {
    format!("{}, {}", smooth_core::i18n::long_date(d), d.y)
}
/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let to: Paint = Rc::new(|v| Rc::new(move |c: &mut Config| c.look.accent.clone_from(&v)));
    swatches(l, "accent", tr("Accent"), tr("Automatic follows the wallpaper"), &st.cfg.look.accent, st.accent, to);
}
/// All hues, stronger towards the edge.
fn wheel() -> Rc<Bitmap> {
    thread_local!(static WHEEL: Rc<Bitmap> = {
        const N: u32 = 360;
        let r = N as f32 / 2.0;
        let mut v = Vec::with_capacity((N * N * 4) as usize);
        for i in 0..N * N {
            let (x, y) = (((i % N) as f32 + 0.5) / r - 1.0, ((i / N) as f32 + 0.5) / r - 1.0);
            let (h, s, l) = smooth_core::color::on_wheel(x, y, 0.55);
            let c = Color::from_hsl(h, s, l);
            v.extend([c.b, c.g, c.r, 1.0].map(|p| (p * 255.0).round() as u8));
        }
        Bitmap::new(N, N, v)
    });
    WHEEL.with(Rc::clone)
}
/// The wheel under a row of colours: hue and strength on it, lightness next to it, or the number typed in.
fn mixer(l: &mut List, w: &Wheel) {
    let Some(r) = l.block(172.0) else { return };
    let c = l.ui.c;
    let r = r.inset(0.0, 3.0);
    l.ui.p.fill(r, ROW_RADIUS, c.card);
    let mut a = r.inset(ROW_PAD, 10.0);
    let disc = a.cut_left(a.h);
    l.ui.p.image(&wheel(), disc, disc.h / 2.0, 1.0);
    let (h, s, _) = w.hsl;
    let (x, y) = (disc.cx() + h.to_radians().cos() * s * disc.w / 2.0, disc.cy() + h.to_radians().sin() * s * disc.h / 2.0);
    l.ui.p.circle(x, y, 9.0, Color::WHITE);
    l.ui.p.circle(x, y, 7.0, w.colour());
    let spot = l.ui.spot(disc, tr("Colour wheel"), disc.h / 2.0, Act::Slide(Slide::Wheel));
    (spot.role, spot.glow, spot.value) = (Role::Slider, None, h / 360.0);
    a.cut_left(26.0);
    let mut top = a.cut_top(44.0);
    l.ui.p.fill(top.cut_left(44.0), 14.0, w.colour());
    top.cut_left(12.0);
    l.ui.field(top.cut_left(130.0).center(130.0, 34.0), Field::Hex, "#7aa2f7", None, 13.0);
    a.cut_top(14.0);
    l.ui.text(tr("Lightness"), a.cut_top(22.0), 12.5, 400, c.dim);
    l.ui.slider(a.cut_top(30.0), w.hsl.2, None, tr("Lightness"), Slide::Light);
}
/// A row of colours; the first, with an A, stands for `auto`, the last opens a wheel with all of them.
pub fn swatches(l: &mut List, key: &str, title: &str, sub: &str, cur: &str, auto: Color, to: Paint) {
    row_of(l, key, title, sub, cur, auto, &to);
    if let Some(w) = l.ui.st.wheel.as_ref().filter(|w| w.key == key) {
        mixer(l, w);
    }
}
fn row_of(l: &mut List, key: &str, title: &str, sub: &str, cur: &str, auto: Color, to: &Paint) {
    let mut choices = vec!["", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf", "#f4f4f5", "#18181b"];
    // Only the accent of everything can follow Windows.
    if key == "accent" {
        choices.insert(1, "windows");
        choices.retain(|c| *c != "#18181b");
    }
    let Some(q) = l.row(title, sub, (choices.len() + 1) as f32 * 31.0 + 10.0) else { return };
    let c = l.ui.c;
    let mut x = q.right();
    let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
    x -= 31.0;
    l.ui.p.image(&wheel(), r.inset(3.0, 3.0), 10.0, 1.0);
    let own = !choices.contains(&cur);
    if own {
        l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
    }
    let s = l.ui.spot(r, tr("Any colour"), 13.0, Act::Wheel(key.into(), Color::parse(cur).unwrap_or(auto), to.clone()));
    s.role = Role::Radio(own);
    s.detail = title.into();
    s.tip = Some(tr("Any colour").into());
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "A",
            "windows" => "W",
            _ => "",
        };
        let own = l.ui.st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(Color::parse(hex)).unwrap_or(auto);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        // Black and white would be lost on glass of the same colour.
        l.ui.p.ring(r.cx(), r.cy(), 10.0, 1.0, 1.0, c.line, c.line);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, if col.luminance() > 0.4 { smooth_core::color::rgb(0x101014) } else { Color::WHITE });
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let name = match *hex {
            "" => tr("Automatic"),
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        let s = l.ui.spot(r, name, 13.0, Act::Set(to(hex.to_string())));
        s.role = Role::Radio(*hex == cur);
        s.detail = title.into();
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}
