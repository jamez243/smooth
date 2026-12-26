//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use crate::layout::Side;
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
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Which news of the agents in T3 Code the pill tells: none, only when one cannot go on alone, or also when one is done.
    Agents { Off, Needed, All }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, how full it is, or how busy the drive is.
    DiskShows { Free, Used, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Lang { Auto, En, Pl });
choice!(Size { Normal, Small, Large, Larger });
choice!(
    /// What lies behind an island: the glass of the theme, a shade, a colour of one's own, only its edge, or nothing.
    Fill { Glass, Shade, Colour, Outline, None }
);
choice!(
    /// What a folder is for. All but the first find their apps by themselves; `Words` asks a model.
    Purpose { Own, Games, Ai, Development, Creative, Internet, Chat, Media, Office, Tools, Words }
);
choice!(
    /// Who answers at an address with a model.
    Provider { OpenaiCompatible, Unsloth, Openai, Codex, Anthropic, Openrouter, Ollama, LmStudio, Azure, Groq, Together, Gemini }
);
choice!(
    /// What the pill says while nothing is going on.
    Idle { Useful, Ask, Date, Greeting, Words }
);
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
#[serde(into = "String", try_from = "String")]
pub enum Island {
    Status,
    Pill,
    Apps,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    /// The model that is loaded on this PC.
    Model,
    /// Opens the conversations with a model.
    Chat,
    Folders,
    Tray,
    /// The weather by itself; without it, it stands next to the clock.
    Weather,
    /// One made by the user, by its number.
    Own(u8),
    /// Blank space. There can be many, told apart by their number.
    Padding(u8),
}

impl From<Island> for String {
    fn from(i: Island) -> String {
        i.id()
    }
}
impl TryFrom<String> for Island {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        Island::from_id(&s).ok_or(s)
    }
}

impl Island {
    /// All but the blank ones and those made by the user.
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Model,
        Island::Chat,
        Island::Folders,
        Island::Tray,
        Island::Weather,
    ];
    pub const PILLS: &'static [Island] = &[Island::Memory, Island::Cpu, Island::Disk, Island::Network, Island::Ai, Island::Github, Island::ScreenTime, Island::Wallpaper, Island::Model, Island::Chat];
    /// What it is made of. Each part can be left out, but not all of them.
    pub fn parts(self) -> &'static [&'static str] {
        match self {
            Island::Memory => &["ring", "number", "amount"],
            Island::Cpu => &["icon", "number", "graph"],
            Island::Disk => &["ring", "number"],
            Island::Network => &["download", "upload"],
            Island::Github => &["icon", "number", "week"],
            Island::ScreenTime => &["apps", "time"],
            Island::Model => &["icon", "name", "graphics"],
            _ => &[],
        }
    }
    /// The name in the settings file.
    pub fn id(self) -> String {
        let name = match self {
            Island::Status => "status",
            Island::Pill => "pill",
            Island::Apps => "apps",
            Island::Memory => "memory",
            Island::Cpu => "cpu",
            Island::Disk => "disk",
            Island::Network => "network",
            Island::Ai => "ai",
            Island::Github => "github",
            Island::ScreenTime => "screen-time",
            Island::Wallpaper => "wallpaper",
            Island::Model => "model",
            Island::Chat => "chat",
            Island::Own(n) => return format!("own-{n}"),
            Island::Folders => "folders",
            Island::Tray => "tray",
            Island::Weather => "weather",
            Island::Padding(n) => return format!("padding-{n}"),
        };
        name.into()
    }
    pub fn from_id(s: &str) -> Option<Island> {
        if let Some(n) = s.strip_prefix("padding-") {
            return n.parse().ok().map(Island::Padding);
        }
        if let Some(n) = s.strip_prefix("own-") {
            return n.parse().ok().map(Island::Own);
        }
        Island::ALL.iter().copied().find(|i| i.id() == s)
    }
    pub fn is_pill(self) -> bool {
        Island::PILLS.contains(&self) || matches!(self, Island::Own(_))
    }
    /// The pill and the apps are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub light: crate::light::Light,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
    pub models: Models,
    /// Pills made by the user.
    pub own: Vec<Own>,
    pub modes: Modes,
}

/// A pill that shows what an address or a script says. Its key is kept by Windows, never here.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Own {
    pub id: u8,
    pub name: String,
    /// An address, or the path of a script.
    pub from: String,
    /// The way to the value in JSON, with dots.
    pub field: String,
    /// Written after the value.
    pub unit: String,
    pub seconds: u32,
}
impl Default for Own {
    fn default() -> Self {
        Self { id: 0, name: String::new(), from: String::new(), field: String::new(), unit: String::new(), seconds: 60 }
    }
}

/// Bars for different things one does.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Modes {
    pub list: Vec<Mode>,
    /// The one in use. Its bar is the one of the settings; that in the list is as old as the last change of mode.
    pub current: String,
    /// The one to use while a game runs; empty for none.
    pub game: String,
    /// Where to go back to after the game.
    pub back: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mode {
    pub name: String,
    pub bar: Bar,
}

/// Models that Smooth may ask. Their keys are kept by Windows, never here.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Models {
    /// Id of the one that answers.
    pub chosen: String,
    pub list: Vec<Endpoint>,
    /// Do not write down what was said.
    pub forget: bool,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Endpoint {
    pub id: String,
    pub name: String,
    pub provider: Provider,
    pub url: String,
    pub model: String,
}
impl Models {
    pub fn chosen(&self) -> Option<&Endpoint> {
        self.list.iter().find(|e| e.id == self.chosen).or(self.list.first())
    }
    /// Add one, or put it in the place of the one with the same id. The first is the one that answers.
    pub fn put(&mut self, e: Endpoint) {
        if self.list.is_empty() {
            self.chosen = e.id.clone();
        }
        match self.list.iter_mut().find(|x| x.id == e.id) {
            Some(x) => *x = e,
            None => self.list.push(e),
        }
    }
    pub fn free_id(&self) -> String {
        (1..).map(|n| format!("model-{n}")).find(|id| self.list.iter().all(|e| e.id != *id)).unwrap_or_default()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub language: Lang,
    pub name: String,
    pub size: Size,
    /// By screen, on top of that: 0.8 is four fifths of the usual size.
    pub screens: BTreeMap<String, f32>,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// They belong to the GoXLR-Sonar bridge while it runs; the pill shows its volume.
    pub sonar_bridge: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    /// Ask GitHub for new versions.
    pub updates: bool,
    /// Argus takes the place of the Task Manager, if it is installed.
    pub argus: bool,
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
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub marquee: bool,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    /// Of its islands, in units of the interface; the pill is a little taller.
    pub height: f32,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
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
    /// Islands kept in the corners; the others stay in the middle.
    pub left: Vec<Island>,
    pub right: Vec<Island>,
    /// Where pills are kept that were not told otherwise, and those that were. Nothing means the middle.
    pub pills_side: Option<Side>,
    pub aligned: Vec<Island>,
    /// One strip of glass behind the whole bar.
    pub full: bool,
    /// Programs whose icon in the notification area is always on the bar, by file name.
    pub tray_pins: Vec<String>,
    pub folders: Vec<Folder>,
    /// Looks of the islands, by their id; "pills" is for every pill without one of its own.
    pub skins: BTreeMap<String, Skin>,
    /// Parts of pills that were taken off, as `cpu graph`.
    pub without: Vec<String>,
}

/// How an island looks, and what it does under the pointer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skin {
    pub fill: Fill,
    /// `#rrggbb` for the shade, the colour or the edge; empty follows the accent.
    pub colour: String,
    pub highlight: bool,
    pub rise: bool,
    pub zoom: bool,
    /// `#rrggbb` of the highlight; empty is the one of the theme.
    pub hover: String,
    /// A name from `glyphs` or a picture; empty is the usual one.
    pub icon: String,
    /// More room between the things in a group, or less.
    pub space: f32,
}
impl Skin {
    /// The least and the most of it.
    pub const SPACES: (f32, f32) = (-6.0, 24.0);
}
impl Default for Skin {
    fn default() -> Self {
        Self { fill: Fill::Glass, colour: String::new(), highlight: true, rise: true, zoom: false, hover: String::new(), icon: String::new(), space: 0.0 }
    }
}
pub const PILLS: &str = "pills";

/// Apps kept together under one button of the bar.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Folder {
    pub name: String,
    /// App ids.
    pub apps: Vec<String>,
    /// A name from `glyphs` or a picture; empty shows the apps in it.
    pub icon: String,
    pub kind: Purpose,
    /// For `Purpose::Words`: what belongs here, in one's own words.
    pub words: String,
    /// Those of `apps` that were found, not put here by hand.
    pub found: Vec<String>,
    /// Taken out by hand: never found again.
    pub out: Vec<String>,
    /// Stands among the pinned apps, after so many of them, and not with the other folders.
    pub among: Option<usize>,
}
impl Folder {
    /// Take in what was found, and let go of what was found before and is no longer.
    pub fn fill(&mut self, found: &[String]) {
        let old = std::mem::take(&mut self.found);
        self.apps.retain(|a| !old.contains(a) || found.contains(a));
        for a in found.iter().filter(|a| !self.out.contains(a)) {
            if !self.apps.contains(a) {
                self.apps.push(a.clone());
                self.found.push(a.clone());
            } else if old.contains(a) {
                self.found.push(a.clone());
            }
        }
    }
    /// Give it another purpose. What it holds stays until something else is found.
    pub fn turn(&mut self, kind: Purpose) {
        self.kind = kind;
        self.out.clear();
        if kind == Purpose::Own {
            self.found.clear();
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
    /// How low and how tall it can be.
    pub const HEIGHTS: (f32, f32) = (20.0, 72.0);
    fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.order.retain(|i| seen.insert(*i));
        self.note_sides();
        for (must, at) in [(Island::Pill, self.order.len() / 2), (Island::Status, 0), (Island::Apps, usize::MAX)] {
            if !self.order.contains(&must) {
                self.order.insert(at.min(self.order.len()), must);
            }
        }
        for f in self.folders.iter_mut().filter(|f| f.name.trim().is_empty()) {
            f.name = "Folder".into();
        }
        for s in self.skins.values_mut() {
            s.space = if s.space.is_finite() { s.space.clamp(Skin::SPACES.0, Skin::SPACES.1) } else { 0.0 };
            for c in [&mut s.colour, &mut s.hover] {
                if !c.is_empty() && Color::parse(c).is_none() {
                    c.clear();
                }
            }
        }
        let (low, tall) = Bar::HEIGHTS;
        self.height = if self.height.is_finite() { self.height.round().clamp(low, tall) } else { 40.0 };
    }
    /// Put an island on the bar, where people look for it.
    pub fn show(&mut self, i: Island) {
        if self.order.contains(&i) {
            return;
        }
        let place = |k: Island| self.order.iter().position(|o| *o == k);
        let at = match i {
            Island::Tray => place(Island::Status),
            Island::Folders => place(Island::Apps).map(|x| x + 1),
            Island::Weather => Some(0),
            _ => None,
        };
        self.order.insert(at.unwrap_or(self.order.len()), i);
        // The icons belong next to the clock, a folder next to the apps, the weather in the far corner.
        match i {
            Island::Weather => self.keep(i, Side::Left),
            Island::Tray => self.keep(i, self.side(Island::Status)),
            Island::Folders => self.keep(i, self.side(Island::Apps)),
            _ if i.is_pill() && !self.aligned.contains(&i) => self.keep(i, self.pills_side.unwrap_or_default()),
            _ => {}
        }
    }
    pub fn side(&self, i: Island) -> Side {
        if self.left.contains(&i) {
            Side::Left
        } else if self.right.contains(&i) {
            Side::Right
        } else {
            Side::Center
        }
    }
    pub fn keep(&mut self, i: Island, side: Side) {
        for v in [&mut self.left, &mut self.right] {
            v.retain(|r| *r != i);
        }
        match side {
            Side::Left => self.left.push(i),
            Side::Right => self.right.push(i),
            Side::Center => {}
        }
    }
    /// Keep a pill in a part of its own, or with `None` where the pills are kept.
    pub fn align(&mut self, i: Island, side: Option<Side>) {
        let all = *self.pills_side.get_or_insert_default();
        self.aligned.retain(|a| *a != i);
        if side.is_some() {
            self.aligned.push(i);
        }
        self.keep(i, side.unwrap_or(all));
    }
    /// Keep all pills there, but for those with a part of their own.
    pub fn align_pills(&mut self, side: Side) {
        self.pills_side = Some(side);
        let own = self.order.iter().filter(|i| matches!(i, Island::Own(_)));
        for i in Island::PILLS.iter().chain(own).filter(|i| !self.aligned.contains(i)).copied().collect::<Vec<_>>() {
            self.keep(i, side);
        }
    }
    /// A pill dragged away from the others has a part of its own from then on.
    fn note_sides(&mut self) {
        let on: Vec<Island> = self.order.iter().copied().filter(|i| i.is_pill()).collect();
        if let (None, Some(side)) = (self.pills_side, on.first().map(|i| self.side(*i))) {
            if side != Side::Center && on.iter().all(|i| self.side(*i) == side) {
                self.pills_side = Some(side);
            }
        }
        let all = self.pills_side.unwrap_or_default();
        for i in on {
            if self.side(i) != all && !self.aligned.contains(&i) {
                self.aligned.push(i);
            }
        }
    }
    /// What is in one part of the bar, from left to right.
    pub fn part(&self, side: Side) -> Vec<Island> {
        self.order.iter().copied().filter(|i| self.side(*i) == side).collect()
    }
    /// Move an island into a part of the bar, before the one that is `at` there.
    pub fn place(&mut self, i: Island, side: Side, at: usize) {
        self.keep(i, side);
        self.order.retain(|o| *o != i);
        let next = self.part(side).get(at).copied();
        let at = next.and_then(|n| self.order.iter().position(|o| *o == n));
        let last = self.part(side).last().and_then(|n| self.order.iter().position(|o| o == n)).map(|x| x + 1);
        self.order.insert(at.or(last).unwrap_or(self.order.len()), i);
    }
    /// Blank space at the end of the middle.
    pub fn add_padding(&mut self) {
        if let Some(i) = (1..=u8::MAX).map(Island::Padding).find(|i| !self.order.contains(i)) {
            self.keep(i, Side::Center);
            self.order.push(i);
        }
    }
    /// Where the look of an island is written: with its own, or with that of all pills.
    pub fn skin_key(&self, i: Island) -> String {
        let id = i.id();
        if i.is_pill() && !self.skins.contains_key(&id) {
            return PILLS.into();
        }
        id
    }
    pub fn skin(&self, i: Island) -> Skin {
        let plain = Skin::default();
        match i {
            Island::Padding(_) => Skin { fill: Fill::None, highlight: false, rise: false, ..plain },
            // The icons have always grown, and a row that also jumps is too much of a good thing.
            Island::Apps => Skin { zoom: self.magnify, ..self.skins.get("apps").cloned().unwrap_or(Skin { rise: false, ..plain }) },
            _ => self.skins.get(&self.skin_key(i)).cloned().unwrap_or(plain),
        }
    }
    /// Change one look. A pill without one of its own starts from that of all pills.
    pub fn dress(&mut self, key: &str, change: impl FnOnce(&mut Skin)) {
        let now = match (self.skins.get(key), Island::from_id(key)) {
            (Some(s), _) => s.clone(),
            (None, Some(i)) => self.skin(i),
            _ => Skin::default(),
        };
        let s = self.skins.entry(key.into()).or_insert(now);
        change(s);
        if key == "apps" {
            self.magnify = s.zoom;
        } else if *s == Skin::default() && (key == PILLS || !self.skins.contains_key(PILLS)) {
            self.skins.remove(key);
        }
    }
    /// A new folder, and its place in the list. `name` gets a number if there is one like it.
    pub fn add_folder(&mut self, name: &str) -> usize {
        let taken = |n: &str| self.folders.iter().any(|f| f.name == n);
        let name = if taken(name) { (2..).map(|n| format!("{name} {n}")).find(|n| !taken(n)).unwrap_or_default() } else { name.into() };
        self.folders.push(Folder { name, ..Default::default() });
        self.show(Island::Folders);
        self.folders.len() - 1
    }
    /// Let a folder stand after so many of the pinned apps, or with the other folders.
    pub fn seat(&mut self, folder: usize, among: Option<usize>) {
        if let Some(f) = self.folders.get_mut(folder) {
            f.among = among;
            self.show(Island::Folders);
        }
    }
    /// Put an app into a folder, or take it out.
    pub fn file(&mut self, folder: usize, app: &str, on: bool) {
        let Some(f) = self.folders.get_mut(folder) else { return };
        for v in [&mut f.apps, &mut f.found, &mut f.out] {
            v.retain(|a| a != app);
        }
        if on {
            f.apps.push(app.into());
        } else if f.kind != Purpose::Own {
            f.out.push(app.into());
        }
    }
    pub fn has(&self, i: Island, part: &str) -> bool {
        !self.without.contains(&format!("{} {part}", i.id()))
    }
    /// Shows a part of a pill or takes it off. The last one stays, or there would be nothing to click.
    pub fn toggle_part(&mut self, i: Island, part: &str) {
        if !self.has(i, part) {
            let key = format!("{} {part}", i.id());
            self.without.retain(|w| *w != key);
        } else if i.parts().iter().filter(|p| self.has(i, p)).count() > 1 {
            self.without.push(format!("{} {part}", i.id()));
        }
    }
    pub fn toggle_tray_pin(&mut self, exe: &str) {
        if self.tray_pins.iter().any(|p| p == exe) {
            self.tray_pins.retain(|p| p != exe);
        } else {
            self.tray_pins.push(exe.into());
            self.show(Island::Tray);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    pub media: bool,
    pub timer: bool,
    pub stash: bool,
    pub todo: bool,
    pub notifications: bool,
    /// A field at the bottom that asks the model.
    pub ask: bool,
    /// Offer the plan of the day every morning.
    pub brief: bool,
    pub idle: Idle,
    /// For [`Idle::Words`].
    pub words: String,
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
    /// Leave out what hardly anyone opens: tools of Windows, helpers, settings.
    pub useful: bool,
    /// A list with folders, as in Windows, or else tiles.
    pub list: bool,
    /// What the user, or a model, put away or wants to see, whatever else is said about it.
    pub hidden: Vec<String>,
    pub shown: Vec<String>,
    /// What a right click on the Start button offers besides power, by name.
    pub start_menu: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    pub muted: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    pub clipboard: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    pub codex: bool,
    /// Ask these programs in the background; each is signed in by itself.
    pub claude: bool,
    pub grok: bool,
    pub antigravity: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl General {
    /// How large everything is on a screen, before what Windows adds.
    pub fn factor(&self, screen: &str) -> f32 {
        self.size.factor() * self.screens.get(screen).copied().unwrap_or(1.0)
    }
}
impl Default for General {
    fn default() -> Self {
        Self {
            language: Lang::Auto,
            name: String::new(),
            size: Size::Normal,
            screens: BTreeMap::new(),
            replace_taskbar: true,
            win_key: true,
            alt_tab: true,
            media_keys: true,
            sonar_bridge: false,
            clips_key: true,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: true,
            argus: true,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: String::new(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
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
            height: 40.0,
            order: vec![Disk, Memory, Cpu, Status, Pill, Apps, Ai],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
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
            left: vec![],
            right: vec![],
            pills_side: None,
            aligned: vec![],
            full: false,
            tray_pins: vec![],
            folders: vec![],
            skins: BTreeMap::new(),
            without: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, timer: true, stash: true, todo: true, notifications: true, ask: true, brief: false, idle: Idle::Useful, words: String::new(), focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self {
            engine: Engine::Google,
            files: true,
            recent: true,
            all_apps: true,
            useful: true,
            list: true,
            hidden: vec![],
            shown: vec![],
            start_menu: ["installed-apps", "task-manager", "files", "windows-settings"].map(String::from).into(),
        }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, muted: vec![] }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self {
            t3: true,
            codex: true,
            claude: false,
            grok: false,
            antigravity: false,
            sources: vec![],
            number: Number::Fullest,
            count: Count::Left,
            detail: Detail::Rings,
            warn: true,
            accounts: BTreeMap::new(),
        }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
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
        let mut c = Config {
            general: section(&t, "general"),
            light: section(&t, "light"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
            models: section(&t, "models"),
            own: t.get("own").and_then(toml::Value::as_array).into_iter().flatten().filter_map(|v| v.clone().try_into().ok()).collect(),
            modes: section(&t, "modes"),
        };
        c.repair();
        c
    }
    pub fn repair(&mut self) {
        let mut seen = std::collections::HashSet::new();
        self.own.retain(|o| seen.insert(o.id));
        for o in &mut self.own {
            o.seconds = o.seconds.clamp(5, 86400);
        }
        for bar in std::iter::once(&mut self.bar).chain(self.modes.list.iter_mut().map(|m| &mut m.bar)) {
            bar.order.retain(|i| !matches!(i, Island::Own(n) if !seen.contains(n)));
            bar.repair();
        }
        let m = &mut self.modes;
        for name in [&mut m.current, &mut m.game, &mut m.back] {
            if !m.list.iter().any(|x| x.name == *name) {
                name.clear();
            }
        }
        self.general.screens.retain(|_, k| k.is_finite() && *k != 1.0);
        self.general.screens.values_mut().for_each(|k| *k = k.clamp(0.5, 2.0));
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.light.repair();
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
    }

    /// Keep the bar as it is now under the name of its mode, and take that of another.
    pub fn enter(&mut self, name: &str) {
        let m = &mut self.modes;
        if m.current == name || !m.list.iter().any(|x| x.name == name) {
            return;
        }
        if let Some(x) = m.list.iter_mut().find(|x| x.name == m.current) {
            x.bar = self.bar.clone();
        }
        if let Some(x) = m.list.iter().find(|x| x.name == name) {
            self.bar = x.bar.clone();
            m.current = name.into();
        }
    }
    /// A new one with the bar as it is now. The first one is in use at once.
    pub fn add_mode(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() || self.modes.list.iter().any(|m| m.name == name) {
            return;
        }
        self.modes.list.push(Mode { name: name.into(), bar: self.bar.clone() });
        if self.modes.list.len() == 1 {
            self.modes.current = name.into();
        }
    }
    /// The bar stays as it is, also when its own mode goes.
    pub fn drop_mode(&mut self, name: &str) {
        self.modes.list.retain(|m| m.name != name);
    }
    /// A game has begun or is over. Whoever chose another mode in the meantime keeps it.
    pub fn play(&mut self, on: bool) {
        let game = self.modes.game.clone();
        if on && !game.is_empty() && self.modes.current != game {
            self.modes.back = self.modes.current.clone();
            self.enter(&game);
        } else if !on {
            let back = std::mem::take(&mut self.modes.back);
            if self.modes.current == game && !back.is_empty() {
                self.enter(&back);
            }
        }
    }
    /// A free number for a pill of one's own.
    pub fn free_own(&self) -> u8 {
        (1..=u8::MAX).find(|n| self.own.iter().all(|o| o.id != *n)).unwrap_or(0)
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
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
    fn a_screen_has_a_size_of_its_own() {
        let mut c = Config::parse("[general]\nsize = \"small\"\n[general.screens]\nA = 0.8\nB = 1.0\nC = 9\nD = nan\n[bar]\nheight = 500");
        assert_eq!((c.general.factor("A"), c.general.factor("B"), c.general.screens["C"]), (0.88 * 0.8, 0.88, 2.0));
        assert_eq!((c.general.screens.len(), c.bar.height), (2, 72.0));
        c.bar.height = f32::NAN;
        c.repair();
        assert_eq!(c.bar.height, 40.0);
    }
    #[test]
    fn modes_keep_their_bars() {
        let mut c = Config::default();
        ["Work", "Gaming", " ", "Work"].iter().for_each(|n| c.add_mode(n));
        assert_eq!((c.modes.list.len(), c.modes.current.as_str()), (2, "Work"));
        c.modes.game = "Gaming".into();
        c.bar.pins = Some(vec!["word".into()]);
        c.play(true);
        assert_eq!((c.modes.current.as_str(), &c.bar.pins), ("Gaming", &None));
        c.bar.height = 60.0;
        c.play(false);
        assert_eq!((c.modes.current.as_str(), c.bar.height, c.bar.pins.as_ref().map(Vec::len)), ("Work", 40.0, Some(1)));
        // Changed by hand while playing: it stays.
        c.play(true);
        c.enter("Work");
        c.play(false);
        c.enter("nowhere");
        assert_eq!((c.modes.current.as_str(), c.modes.back.as_str()), ("Work", ""));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.drop_mode("Work");
        c.repair();
        assert_eq!((c.modes.current.as_str(), c.bar.pins.is_some()), ("", true));
    }
    #[test]
    fn own_pills_come_and_go() {
        let mut c = Config::parse("[[own]]\nid = 1\nname = \"a\"\nseconds = 0\n[[own]]\nid = \"x\"\n[[own]]\nid = 1\n[bar]\norder = [\"own-1\", \"own-7\", \"apps\"]");
        assert_eq!((c.own.len(), c.own[0].seconds, c.free_own()), (1, 5, 2));
        assert!(c.bar.order.contains(&Island::Own(1)) && !c.bar.order.contains(&Island::Own(7)));
        c.bar.align_pills(Side::Right);
        assert_eq!(c.bar.side(Island::Own(1)), Side::Right);
        c.own.clear();
        c.repair();
        assert!(!c.bar.order.contains(&Island::Own(1)));
    }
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
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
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
    fn a_pill_keeps_its_last_part() {
        let mut c = Config::default();
        c.bar.toggle_part(Island::Cpu, "graph");
        c.bar.toggle_part(Island::Cpu, "icon");
        c.bar.toggle_part(Island::Cpu, "number");
        assert!(c.bar.has(Island::Cpu, "number") && !c.bar.has(Island::Cpu, "graph") && c.bar.has(Island::Memory, "number"));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_part(Island::Cpu, "graph");
        assert!(c.bar.has(Island::Cpu, "graph"));
    }
    #[test]
    fn folders_survive_and_keep_their_names_apart() {
        let mut c = Config::default();
        let (a, b) = (c.bar.add_folder("Games"), c.bar.add_folder("Games"));
        c.bar.file(a, "steam:1", true);
        c.bar.file(a, "steam:1", true);
        c.bar.file(b, "x", true);
        c.bar.file(b, "x", false);
        assert_eq!((c.bar.folders[a].apps.len(), c.bar.folders[b].name.as_str(), c.bar.folders[b].apps.len()), (1, "Games 2", 0));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Folders).count(), 1);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn icons_go_where_the_clock_is() {
        let mut b = Bar::default();
        b.keep(Island::Status, Side::Right);
        b.show(Island::Tray);
        let at = |i| b.order.iter().position(|o| *o == i).unwrap();
        assert_eq!(at(Island::Tray) + 1, at(Island::Status));
        assert!(b.right.contains(&Island::Tray));
        b.toggle_tray_pin("a.exe");
        assert_eq!(b.tray_pins, ["a.exe"]);
        b.toggle_tray_pin("a.exe");
        assert!(b.tray_pins.is_empty());
    }
    #[test]
    fn islands_go_where_they_are_put() {
        use Island::*;
        let mut b = Bar { order: vec![Disk, Cpu, Status, Pill, Apps], ..Default::default() };
        b.place(Cpu, Side::Left, 0);
        b.place(Disk, Side::Left, 0);
        b.place(Status, Side::Right, 9);
        assert_eq!((b.part(Side::Left), b.part(Side::Center), b.part(Side::Right)), (vec![Disk, Cpu], vec![Pill, Apps], vec![Status]));
        b.place(Disk, Side::Left, 1);
        b.place(Apps, Side::Center, 0);
        assert_eq!((b.part(Side::Left), b.part(Side::Center)), (vec![Cpu, Disk], vec![Apps, Pill]));
        b.place(Disk, Side::Center, 1);
        assert_eq!((b.part(Side::Left), b.part(Side::Center), b.order.len()), (vec![Cpu], vec![Apps, Disk, Pill], 5));
    }
    #[test]
    fn a_pill_follows_the_others_until_it_has_a_part_of_its_own() {
        use Island::*;
        let mut c = Config::default();
        for i in [Cpu, Disk, Memory] {
            c.bar.show(i);
        }
        c.bar.align(Disk, Some(Side::Left));
        c.bar.align_pills(Side::Right);
        assert_eq!([Cpu, Disk, Memory].map(|i| c.bar.side(i)), [Side::Right, Side::Left, Side::Right]);
        c.bar.align(Disk, None);
        c.bar.show(Network);
        assert_eq!([Disk, Network].map(|i| c.bar.side(i)), [Side::Right; 2]);
        // Dragged elsewhere, it stays there.
        c.bar.place(Cpu, Side::Center, 0);
        c.repair();
        c.bar.align_pills(Side::Left);
        assert_eq!([Cpu, Disk].map(|i| c.bar.side(i)), [Side::Center, Side::Left]);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        // Settings from before this was there: all pills in a corner means that they are kept there.
        let old = Config::parse("[bar]\norder = [\"pill\", \"cpu\", \"disk\", \"apps\", \"status\"]\nright = [\"cpu\", \"disk\"]");
        assert_eq!((old.bar.pills_side, old.bar.aligned.len()), (Some(Side::Right), 0));
    }
    #[test]
    fn blank_space_can_be_stacked() {
        let mut c = Config::default();
        c.bar.add_padding();
        c.bar.add_padding();
        c.bar.keep(Island::Padding(2), Side::Left);
        assert_eq!(c.bar.order.iter().filter(|i| matches!(i, Island::Padding(_))).count(), 2);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        assert!(Island::ALL.iter().all(|i| Island::from_id(&i.id()) == Some(*i)) && Island::from_id("padding-x").is_none());
    }
    #[test]
    fn a_pill_looks_like_the_others_until_told_otherwise() {
        let mut c = Config::default();
        c.bar.dress(PILLS, |s| s.fill = Fill::Outline);
        assert_eq!((c.bar.skin(Island::Cpu).fill, c.bar.skin(Island::Status).fill), (Fill::Outline, Fill::Glass));
        c.bar.dress("cpu", |s| s.zoom = true);
        c.bar.dress(PILLS, |s| s.fill = Fill::Shade);
        assert_eq!((c.bar.skin(Island::Cpu).fill, c.bar.skin(Island::Disk).fill), (Fill::Outline, Fill::Shade));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        // Back to how everything looks at first: nothing to write down.
        c.bar.skins.remove("cpu");
        c.bar.dress(PILLS, |s| s.fill = Fill::Glass);
        assert!(c.bar.skins.is_empty());
    }
    #[test]
    fn a_folder_that_fills_itself_respects_what_was_done_by_hand() {
        let ids = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let mut b = Bar::default();
        let n = b.add_folder("Games");
        b.file(n, "mine", true);
        b.folders[n].turn(Purpose::Games);
        b.folders[n].fill(&ids(&["a", "b", "mine"]));
        assert_eq!(b.folders[n].apps, ["mine", "a", "b"]);
        b.file(n, "a", false);
        b.folders[n].fill(&ids(&["a", "c"]));
        assert_eq!((&b.folders[n].apps, &b.folders[n].found), (&ids(&["mine", "c"]), &ids(&["c"])));
        b.folders[n].turn(Purpose::Own);
        b.folders[n].fill(&[]);
        assert_eq!(b.folders[n].apps, ["mine", "c"]);
    }
    #[test]
    fn the_first_model_answers() {
        let mut m = Models::default();
        for name in ["one", "two"] {
            m.put(Endpoint { id: m.free_id(), name: name.into(), ..Default::default() });
        }
        assert_eq!((m.chosen().unwrap().name.as_str(), m.list[1].id.as_str()), ("one", "model-2"));
        m.list.remove(0);
        assert_eq!((m.chosen().unwrap().name.as_str(), m.free_id().as_str()), ("two", "model-1"));
        let c = Config { models: m, ..Default::default() };
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }
    #[test]
    fn the_weather_goes_to_the_far_corner() {
        let mut b = Bar::default();
        b.keep(Island::Apps, Side::Left);
        b.show(Island::Weather);
        assert_eq!(b.part(Side::Left), [Island::Weather, Island::Apps]);
        assert!(!Island::Weather.is_pill() && !Island::Weather.fixed() && Island::Chat.is_pill());
    }
    #[test]
    fn a_file_from_before_still_works() {
        let c = Config::parse("[home]\ncalendar = false\ntodo = false\n[bar]\nmagnify = false\n");
        assert!(!c.home.todo && c.home.media && !c.bar.magnify && !c.bar.full);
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
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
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
    fn the_sonar_bridge_is_off_until_asked_for() {
        let old = "[general]\nmedia_keys = true\n";
        assert!(!Config::parse(old).general.sonar_bridge);
        assert!(Config::parse(&format!("{old}sonar_bridge = true\n")).general.sonar_bridge);
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
