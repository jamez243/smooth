//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::{Agent, Phase};
use smooth_core::chats::Chats;
use smooth_core::color::{Color, Palette};
use smooth_core::commands::Command;
use smooth_core::config::{Agents, AppsOn, Config, Endpoint, Island, Own, Provider, Purpose};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::i18n::tr;
use smooth_core::ics::Event;
use smooth_core::llm::Turn;
use smooth_core::release::{Base, Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start,
    Code,
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The month and what is planned.
    Calendar,
    /// A conversation with the model.
    Ask,
    /// The apps of one folder on the bar.
    Folder(usize),
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Wifi,
    Bluetooth,
    Sound,
    /// Microphones.
    /// What sound comes out of, and which microphone listens.
    Devices,
    Power,
    /// Brightness of each screen, and by the time of day.
    Light,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    StartApp(String),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    /// Which folder an app goes into.
    AddTo(String),
    Folder(usize),
    /// An app in a folder.
    Filed(usize, String),
    /// Blank space on the bar.
    Space(Island),
    /// Of the bar, or of what is on it.
    Bar(Option<Island>),
    /// Of the Start button.
    Start,
    Power,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    General,
    Look,
    Bar,
    Areas,
    Home,
    Search,
    Alerts,
    Keys,
    Ai,
    Models,
    Own,
    Modes,
    Feeds,
    Privacy,
    Advanced,
    About,
}
impl Page {
    pub const ALL: [Page; 16] = [
        Page::General,
        Page::Look,
        Page::Bar,
        Page::Areas,
        Page::Home,
        Page::Search,
        Page::Alerts,
        Page::Keys,
        Page::Ai,
        Page::Models,
        Page::Own,
        Page::Modes,
        Page::Feeds,
        Page::Privacy,
        Page::Advanced,
        Page::About,
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Stash,
    Todo,
    Notes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Search,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Calendar,
    /// A file or address with limits.
    Limits,
    Name,
    Font,
    Filter,
    /// The search in what was copied.
    Clips,
    /// The name of the open folder.
    Folder,
    /// Looks for apps to put into it.
    AddApps,
    /// What a folder is for, in one's own words.
    Words,
    /// What the pill says while nothing is going on.
    Idle,
    /// The number of a colour.
    Hex,
    /// The next question for the model.
    Ask,
    ModelUrl,
    ModelKey,
    Model,
    ModelName,
    /// A pill of one's own.
    OwnName,
    OwnFrom,
    OwnPath,
    OwnUnit,
    OwnKey,
    /// What a pill should show.
    OwnWish,
    /// The name of a new mode.
    Mode,
    /// What a theme should be like.
    Wish,
}
impl Field {
    /// Shown as dots, never read out and never copied.
    pub fn secret(self) -> bool {
        matches!(self, Field::WifiPassword | Field::ModelKey | Field::OwnKey)
    }
}

/// A model that is being added or changed.
#[derive(Clone, Debug, PartialEq)]
pub struct Wizard {
    /// From 0.
    pub step: u8,
    pub e: Endpoint,
    /// How it was before, if it is one that is there already.
    pub saved: Option<Endpoint>,
    /// What the server has to offer.
    pub models: Vec<String>,
    pub test: Test,
    /// Answers to an earlier question do not count.
    pub run: u64,
    pub problem: Option<String>,
}
impl Wizard {
    /// A saved key goes only where it was meant to go.
    pub fn keeps_key(&self) -> bool {
        self.saved.as_ref().is_some_and(|s| s.provider == self.e.provider && s.url == self.e.url)
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum Test {
    Rest,
    Running,
    Good(String),
    Bad(String),
}

/// A pill of one's own while it is being made.
#[derive(Clone, Debug, PartialEq)]
pub struct Making {
    pub own: Own,
    pub saved: Option<Own>,
    pub test: Test,
    pub run: u64,
    pub problem: Option<String>,
    /// A script a model wrote. It becomes a file, and runs, only when the user says so.
    pub script: Option<String>,
    /// What the model said about it.
    pub note: String,
}
/// A pill a model is making.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Wishing {
    pub waits: Option<u64>,
    pub said: Option<String>,
}
/// What such a pill was told last.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    pub value: Option<String>,
    pub trouble: Option<String>,
    pub at: i64,
    pub waits: bool,
}
/// Changing the whole look at once.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Themes {
    pub before: Option<Box<Config>>,
    pub said: Option<String>,
    pub waits: bool,
}
/// The server with models on this PC.
#[derive(Clone, Debug, PartialEq)]
pub struct Local {
    pub name: String,
    pub models: Vec<smooth_core::local::Loaded>,
    pub trouble: Option<String>,
    /// Memory of the graphics card: used and all.
    pub card: Option<(u64, u64)>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    /// Brightness of all screens, and of one.
    Dim,
    Brightness(isize),
    /// By the time of day: `true` for the day.
    Hours(bool),
    App(String),
    Seek,
    Tint,
    /// Of the bar.
    Height,
    /// Between the things in a part of the bar, by its key.
    Space(String),
    /// Hue and strength of a colour; as a number only the hue.
    Wheel,
    Light,
    IconSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A colour being mixed.
#[derive(Clone)]
pub struct Wheel {
    /// The row of colours it belongs to.
    pub key: String,
    /// Hue 0–360, strength and lightness 0–1.
    pub hsl: (f32, f32, f32),
    pub to: Paint,
}
impl Wheel {
    pub fn colour(&self) -> Color {
        Color::from_hsl(self.hsl.0, self.hsl.1, self.hsl.2)
    }
}
/// What a colour, written as `#rrggbb`, changes.
pub type Paint = Rc<dyn Fn(String) -> Change>;

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// What happens when something is clicked.
#[derive(Clone)]
pub enum Act {
    None,
    Open(What),
    Toggle(What),
    Close,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    Uninstall(String),
    HideApp(String),
    /// A new folder on the bar, with this app in it.
    NewFolder(Option<String>),
    DropFolder(usize),
    /// Look for apps to put into a folder, or go back to what is in it.
    AddApps(Option<usize>),
    /// What a folder is for.
    Purpose(usize, Purpose),
    /// Let the model say which apps fit.
    AskFolder(usize),
    /// Open or close a part of the settings.
    Fold(String),
    /// Show the settings of a part of the bar.
    Area(String),
    /// A pill of one's own, from this address.
    OwnNew(String),
    OwnScript,
    /// Let a model make one.
    OwnWish,
    OwnEdit(u8),
    OwnRemove(u8),
    OwnEvery(u32),
    OwnTry,
    OwnSave,
    OwnCancel,
    OwnAsk(u8),
    /// Another mode, with its own bar.
    Enter(String),
    ModesSetUp,
    ThemeSave,
    ThemeOpen,
    ThemeWish,
    ThemeUndo,
    StopModel(String),
    ModelNew,
    ModelEdit(String),
    ModelRemove(String),
    ModelType(Provider),
    ModelStep(i8),
    ModelTest,
    ModelTry,
    ModelPick(String),
    ModelSave,
    ModelCancel,
    ChooseIcon(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    TimerStop,
    Tab(Tab),
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    Agent(String),
    NoteDismiss(u32),
    NotesClear,
    CopyCode,
    Day(Date),
    Month,
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Result(usize),
    Session(Session),
    Wifi(bool),
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    /// Choose the file with a client, and sign in with it.
    Ask(About),
    /// Begin again.
    AskNew,
    /// Go on with an earlier conversation, or forget it.
    Chat(u64),
    ChatForget(u64),
    ChatsForget,
    /// The first one the list shows.
    ChatsFrom(usize),
    AskCopy,
    /// The chat gets a window of its own, or puts it away.
    PopOut,
    Stow,
    Do(Vec<Command>),
    Town(Town),
    Set(Change),
    /// Open or close the wheel under a row of colours.
    Wheel(String, Color, Paint),
    Autostart(bool),
    ClaudeSetup,
    /// Sign in to a service in its own program.
    LogIn(crate::jobs::Service),
    /// Open or close a folder in the list of Start, or the rest of the list.
    StartFold(String),
    /// Show an app in the list of Start, or put it away.
    StartShow(String, bool),
    /// Let the model say what to put away.
    StartSort,
    /// Install a package with winget.
    Install(&'static str),
    /// Ask for a new version now.
    LookForUpdate,
    Update,
    ColorPicker,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// A thread of T3 Code.
    Thread(String),
    Update,
    /// The model has answered.
    Answer,
    /// It has, in a conversation that was not on show.
    Chat(u64),
    /// The day begins.
    Brief,
    /// A model has made a pill.
    Own,
    /// The settings, where the versions are.
    Versions,
}

/// What a model is asked about.
#[derive(Clone, Debug, PartialEq)]
pub enum About {
    Question(String),
    /// Something that was copied.
    Clip(u64, Job),
    /// The notifications that wait.
    Notes,
    /// Today.
    Brief,
    /// A picture, by its path. The question comes from the user.
    Picture(String),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Job {
    Summarize,
    Rewrite,
    Translate,
}
/// A conversation.
#[derive(Clone, Debug, Default)]
pub struct Talk {
    /// Its number among those that are kept, or 0.
    pub id: u64,
    /// What the model is told before the first question. Nobody has to read it.
    pub head: String,
    pub turns: Vec<Turn>,
    pub picture: Option<String>,
    /// Which question it thinks about, so that a late answer to another one can be told apart.
    pub waits: Option<u64>,
    pub failed: Option<String>,
    /// What it would do, if it may.
    pub offer: Vec<Command>,
    /// Whether it may offer to do something at all.
    pub hands: bool,
}

/// Said when the original has a new version.
pub const LATER: &str = "This fork may take in some of the changes later";

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// The newest one of the original.
    pub base: Option<Base>,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking,
    Fetching(f32),
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    /// One of the original that is not in here yet.
    pub fn new_base(&self) -> Option<&Base> {
        self.base.as_ref().filter(|b| b.version > Version::own().base())
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Fetching(_) | Stage::Ready)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    /// Agents that wait or work, when there is nothing else to tell.
    Agents,
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    Media,
    Next(usize),
    Idle,
}

/// Our own settings among the apps on the bar, while their window is open.
pub const SETTINGS: &str = "smooth:settings";
pub const CHAT: &str = "smooth:chat";
/// What has a window of its own among those of others. On the bar each goes by an id, as apps do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Desk {
    Settings,
    Chat,
}
impl Desk {
    pub fn of(w: &What) -> Option<Desk> {
        match w {
            What::Settings(_) => Some(Desk::Settings),
            What::Ask => Some(Desk::Chat),
            _ => None,
        }
    }
    pub fn by_id(id: &str) -> Option<Desk> {
        [Desk::Settings, Desk::Chat].into_iter().find(|d| d.id() == id)
    }
    pub fn id(self) -> &'static str {
        match self {
            Desk::Settings => SETTINGS,
            Desk::Chat => CHAT,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Desk::Settings => tr("Settings"),
            Desk::Chat => tr("Ask"),
        }
    }
    pub fn glyph(self) -> char {
        match self {
            Desk::Settings => crate::ui::g::SETTINGS,
            Desk::Chat => crate::ui::g::CHAT,
        }
    }
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,

    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    pub levels: [f32; os::audio::BANDS],
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    pub battery: Option<os::power::Battery>,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    /// What the pill shows in place of the volume of Windows: that of the Sonar bridge.
    pub overall: Option<f32>,
    pub tray: Vec<os::tray::Icon>,
    /// File names of the programs behind these, in the same order; empty if unknown.
    pub tray_exe: Vec<String>,
    /// Where those programs are.
    pub tray_path: Vec<String>,
    /// The folder whose name is in the field.
    pub naming: usize,
    /// It shows apps to choose from.
    pub adding: bool,
    /// The folder whose words are in the field, the one a model thinks about, and what came of it.
    pub wording: usize,
    pub asking: Option<usize>,
    pub asked: Option<(usize, String)>,
    /// Parts of the settings that are open.
    pub unfolded: HashSet<String>,
    /// The row that hangs on the pointer.
    pub dragged: Option<Island>,
    pub wheel: Option<Wheel>,
    /// How far down the next panel begins.
    /// The chat has a window of its own.
    pub chat_out: bool,
    pub resume: Cell<Option<f32>>,
    pub wizard: Option<Wizard>,

    pub weather: Option<Weather>,
    pub talk: Talk,
    pub chats: Chats,
    /// Questions that are on their way, and the conversations they belong to.
    pub pending: HashMap<u64, u64>,
    pub chats_from: usize,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub found: crate::jobs::Found,
    pub github: Vec<(Date, u8, u32)>,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    pub recent: Vec<(String, String)>,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    pub day: Date,
    pub month: bool,
    pub drafts: BTreeMap<Field, TextBox>,
    pub making: Option<Making>,
    pub wishing: Wishing,
    pub readings: BTreeMap<u8, Reading>,
    pub themes: Themes,
    pub local: Option<Local>,
    /// Tokens a second in the last answer of a model at home.
    pub pace: Option<f32>,
    /// The model that is being unloaded.
    pub stopping: Option<String>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// All that are connected, the main one first.
    pub monitors: Vec<os::util::Monitor>,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub claude_ready: bool,
    /// What is unfolded in the list of Start.
    pub start_open: HashSet<String>,
    /// The model is sorting the list, and what came of it last time.
    pub start_sorting: bool,
    pub start_said: Option<String>,
    /// Packages being installed or signed in to, or what went wrong with them.
    pub getting: std::collections::BTreeMap<&'static str, Option<String>>,
    pub autostart: bool,
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::color::rgb(0x7aa2f7);
        let now = os::util::local_now();
        State {
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            track: None,
            players: vec![],
            cover: None,
            levels: Default::default(),
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            battery: None,
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            traffic: Default::default(),
            top: vec![],
            notes: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            overall: None,
            tray: vec![],
            tray_exe: vec![],
            tray_path: vec![],
            naming: 0,
            adding: false,
            wording: 0,
            asking: None,
            asked: None,
            unfolded: Default::default(),
            dragged: None,
            wheel: None,
            chat_out: false,
            resume: Cell::new(None),
            wizard: None,
            making: None,
            wishing: Default::default(),
            readings: Default::default(),
            themes: Themes::default(),
            local: None,
            pace: None,
            stopping: None,
            weather: None,
            talk: Talk::default(),
            chats: Default::default(),
            pending: Default::default(),
            chats_from: 0,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            found: Default::default(),
            github: vec![],
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            timer: None,
            tab: Tab::Stash,
            day: Date::of(now),
            month: false,
            drafts: Default::default(),
            field: None,
            results: vec![],
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            monitors: vec![],
            main: 0,
            claude_ready: false,
            start_open: Default::default(),
            start_sorting: false,
            start_said: None,
            getting: Default::default(),
            autostart: false,
        }
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        let (id, name) = (&n.aumid, &n.app);
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).clone()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(d) = Desk::by_id(id) {
            return d.name().into();
        }
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    /// What a program is called: as in Start, unless several share it, else what its file says.
    pub fn program(&self, path: &str) -> String {
        let mut known = self.apps.iter().filter(|a| !path.is_empty() && a.target.eq_ignore_ascii_case(path));
        match (known.next(), known.next()) {
            (Some(a), None) => a.name.clone(),
            _ => self.app_name(path),
        }
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    pub fn pill(&self) -> Pill {
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if self.timer.is_some() {
            Pill::Timer
        } else if self.track.as_ref().is_some_and(|t| t.playing) {
            Pill::Media
        } else if let Some(i) = self.next_event() {
            Pill::Next(i)
        } else if !self.busy_agents().is_empty() {
            Pill::Agents
        } else if self.track.is_some() {
            Pill::Media
        } else {
            Pill::Idle
        }
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// The agents that wait for the user, or else those at work, if that is of interest.
    pub fn busy_agents(&self) -> Vec<&Agent> {
        let all = || self.agents.iter().flatten();
        let waiting: Vec<_> = all().filter(|a| a.phase.waits()).collect();
        if waiting.is_empty() && self.cfg.alerts.agents == Agents::All {
            all().filter(|a| a.phase == Phase::Working).collect()
        } else {
            waiting
        }
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// An event starting within the hour.
    fn next_event(&self) -> Option<usize> {
        self.events.iter().position(|e| !e.all_day && e.start >= self.now - 300 && e.start <= self.now + 3600)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
}
