//! Work done away from the interface: files, network, pictures. Each job sends its result back.
use crate::state::Local;
use smooth_core::agents::Agent;
use smooth_core::color::Color;
use smooth_core::config::{Endpoint, Own, Provider};
use smooth_core::date::{self, Date};
use smooth_core::feeds::{self, Town, Weather};
use smooth_core::google;
use smooth_core::i18n::{plural, tr};
use smooth_core::ics::{self, Event};
use smooth_core::llm::{self, Request, Turn};
use smooth_core::removal::Remove;
use smooth_core::stash::{is_shot, Picture, StashKind};
use smooth_core::usage::{self, Plan};
use smooth_core::{local, own, theme};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use smooth_platform::run::Said;
use smooth_platform::util::{data_dir, hwnd, thread, to_local};
use smooth_platform::{codex, web, Post};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;

/// Everything that arrives from other threads.
pub enum Msg {
    Key(os::keys::Key),
    Track(Option<os::media::Track>),
    Levels([f32; os::audio::BANDS]),
    Sound(os::audio::Sound),
    Net(os::net::Net),
    Screens(Vec<os::power::Screen>),
    InUse(os::privacy::InUse),
    Notes(os::notify::Event),
    Tray(os::tray::Event),
    Windows(os::wins::Change),
    Stats(os::stats::Stats, Option<Vec<os::stats::Process>>),
    Copied(Copied),
    /// The pointer moves with something dragged out of the stash.
    Dragged,
    /// It has been let go; `true` when somebody took it.
    Taken(bool),
    Icon(String, Option<Pixels>),
    /// The id and the name of an app that is gone, or what went wrong.
    Uninstalled(String, String, Result<(), String>),
    Apps(Vec<os::apps::App>),
    /// The apps a model would put away.
    Rare(Result<Vec<String>, String>),
    /// A program was installed, or signed in to, by its package.
    Got(&'static str, Result<(), String>),
    /// The file with a client for Google.
    GoogleFile(google::Client),
    /// Installed apps changed on this computer.
    AppsChanged,
    /// What is pinned to the Windows taskbar.
    Pins(Vec<smooth_core::tasks::Shortcut>),
    Name(String, String),
    Recent(Vec<(String, String)>),
    Files(String, Vec<os::files::Hit>),
    Weather(Option<Weather>),
    Towns(Vec<Town>),
    Events(Vec<Event>),
    /// Signed in, or why not.
    /// What the model answered to which question.
    Said(u64, Result<String, String>),
    /// What a pill of the user's own is to show.
    Own(u8, Result<String, String>),
    /// The same for one that is still being made.
    Tried(u64, Result<String, String>),
    Script(String),
    /// A pill made by a model, and what it showed when it was tried, if it was.
    Made(u64, Result<(own::Made, Option<Result<String, String>>), String>),
    /// The text of a theme, or what went wrong.
    Theme(Result<String, String>),
    /// What became of saving one.
    ThemeSaved(Result<(), String>),
    Local(Local, Option<f32>),
    /// A model was told to go.
    Stopped(Result<(), String>),
    Google(Result<(), String>),
    /// Google wants a new sign-in.
    GoogleOver,
    Github(Vec<(Date, u8, u32)>),
    Limits(Vec<Plan>, Found),
    Release(crate::update::Answer),
    /// How much of the new version is here, 0–1.
    Fetched(f32),
    /// It is in place, or what went wrong.
    Updated(Result<(), String>),
    /// The threads of T3 Code, if they could be read.
    Agents(Option<Vec<Agent>>),
    /// A small picture of the desktop, its colour, and blurred ones for glass, by screen.
    Wallpaper(Pixels, Option<Color>, Vec<(isize, Pixels)>),
    Wallpapers(Vec<String>),
    ChosenIcon(String, String),
    /// A test of a model: what it said, and what models there are.
    Tested(u64, Result<(String, Option<Vec<String>>), String>),
    /// Apps a model has chosen for a folder with these words.
    Sorted(usize, String, Result<Vec<String>, String>),
    /// Colour under the pointer while picking; `true` when it was clicked.
    Picked(Option<(Color, i32, i32, bool)>),
}

/// A way back to the interface's thread, which it wakes up.
#[derive(Clone)]
pub struct Link {
    tx: Sender<Msg>,
    host: isize,
    woken: Arc<AtomicBool>,
}
impl Link {
    pub fn new(host: isize) -> (Link, Receiver<Msg>) {
        let (tx, rx) = channel();
        (Link { tx, host, woken: Default::default() }, rx)
    }
    pub fn send(&self, m: Msg) {
        let _ = self.tx.send(m);
        // One wake-up is enough for any number of messages.
        if !self.woken.swap(true, SeqCst) {
            unsafe {
                let _ = PostMessageW(Some(hwnd(self.host)), crate::win::WAKE, WPARAM(0), LPARAM(0));
            }
        }
    }
    /// Call before reading the messages.
    pub fn awake(&self) {
        self.woken.store(false, SeqCst);
    }
    pub fn post<T: 'static>(&self, wrap: fn(T) -> Msg) -> Post<T> {
        let me = Mutex::new(self.clone());
        Arc::new(move |v| me.lock().unwrap().send(wrap(v)))
    }
}

/// Loads pictures. Windows takes some 35 ms for one icon of a store app, hence several threads.
pub struct Loader(Sender<String>);
impl Loader {
    pub fn new(link: &Link) -> Loader {
        let (tx, rx) = channel::<String>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..4 {
            let (rx, link) = (rx.clone(), link.clone());
            thread("pictures", move || loop {
                let Ok(key) = rx.lock().unwrap().recv() else { return };
                let p = crate::icons::load(&key);
                link.send(Msg::Icon(key, p));
            });
        }
        Loader(tx)
    }
    pub fn load(&self, key: String) {
        let _ = self.0.send(key);
    }
}

pub struct Copied {
    pub kind: StashKind,
    pub picture: Option<Picture>,
    /// A small version of a screenshot, to show at once.
    pub small: Option<Pixels>,
}

/// Reads what was copied, when told that something was. Programs may take their time to hand it over,
/// and a big picture takes a while to save.
pub fn clips(link: &Link) -> Sender<()> {
    let (tx, rx) = channel::<()>();
    let link = link.clone();
    thread("clipboard", move || {
        let mut sequence = 0;
        while rx.recv().is_ok() {
            // Of several in a row only the last is still there.
            while rx.try_recv().is_ok() {}
            // What we copied ourselves is already where it belongs.
            if os::clipboard::owner() == link.host {
                continue;
            }
            // Asked first: the program may be gone once its picture has been read.
            let from = os::clipboard::owner_program().unwrap_or_default();
            let plain = |kind| Some(Copied { kind, picture: None, small: None });
            let c = os::clipboard::read_changed(0, &mut sequence).and_then(|c| match c {
                os::clipboard::Clip::Text(t) => plain(StashKind::Text(t)),
                os::clipboard::Clip::Files(f) => plain(StashKind::Files(f)),
                os::clipboard::Clip::Image(p) => keep_picture(&p, None, &from),
                os::clipboard::Clip::Png(b) => keep_picture(&os::image::decode(&b, 0).ok()?, Some(&b), &from),
            });
            if let Some(c) = c {
                link.send(Msg::Copied(c));
            }
        }
    });
    tx
}
/// The longer side of a picture that is looked at closely.
pub const BIG: u32 = 720;
/// Save a picture that was copied. It gets a name that says something wherever it is dragged to, in a
/// folder of its own.
fn keep_picture(p: &Pixels, png: Option<&[u8]>, from: &str) -> Option<Copied> {
    let shot = is_shot(from, os::keys::since_snip());
    let dir = data_dir().join("stash");
    // The same picture gets the same name, so copying it twice keeps it once.
    let sum = p.bgra.as_chunks::<8>().0.iter().fold(p.w as u64 * 31 + p.h as u64, |h, c| (h.rotate_left(5) ^ u64::from_le_bytes(*c)).wrapping_mul(0x517c_c1b7_2722_0a95));
    let own = dir.join(format!("{sum:016x}"));
    // Versions before 0.4 had no folders.
    let old = own.with_extension("png");
    let there = || std::fs::read_dir(&own).ok()?.flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "png"));
    let path = match Some(old).filter(|o| o.exists()).or_else(there) {
        Some(p) => p,
        None => {
            std::fs::create_dir_all(&own).ok()?;
            let what = if shot { tr("Screenshot") } else { tr("Picture") };
            let path = own.join(format!("{what} {}.png", date::stamp(os::util::local_now())));
            match png {
                Some(b) => smooth_core::store::write_atomic(&path, b).ok()?,
                None => os::image::save_png(&path, p).ok()?,
            }
            path
        }
    };
    let k = (BIG as f32 / p.w.max(p.h) as f32).min(1.0);
    Some(Copied {
        picture: Some(Picture { w: p.w, h: p.h, bytes: path.metadata().map_or(0, |m| m.len()), shot }),
        small: shot.then(|| p.shrink((p.w as f32 * k) as u32, (p.h as f32 * k) as u32)),
        kind: StashKind::Image(path.to_string_lossy().into_owned()),
    })
}

/// Measures the computer when asked: `Some(true)` also lists what takes the most memory, `Some(false)` processor.
pub fn stats(link: &Link) -> Sender<Option<bool>> {
    let (tx, rx) = channel::<Option<bool>>();
    let link = link.clone();
    thread("stats", move || {
        let mut s = os::stats::Sampler::default();
        while let Ok(mut top) = rx.recv() {
            while let Ok(t) = rx.try_recv() {
                top = t;
            }
            let now = s.sample();
            link.send(Msg::Stats(now, top.map(|m| s.top(6, m))));
        }
    });
    tx
}

static APPS: AtomicU64 = AtomicU64::new(0);
pub fn apps(link: &Link) {
    let link = link.clone();
    let turn = APPS.fetch_add(1, SeqCst) + 1;
    thread("apps", move || {
        // Quick to read, so the bar does not wait for the list of apps to have its pins.
        link.send(Msg::Pins(os::apps::taskbar_pins()));
        let mut v = os::apps::installed();
        for g in os::apps::steam() {
            // Steam puts shortcuts of its own into the Start menu.
            if !v.iter().any(|a| a.name == g.name) {
                v.push(g);
            }
        }
        v.sort_by_key(|a| a.name.chars().flat_map(|c| smooth_core::search::fold(c).to_lowercase()).collect::<String>());
        // A newer scan has started in the meantime.
        if APPS.load(SeqCst) == turn {
            link.send(Msg::Apps(v));
        }
    });
}
/// Remove an app, and tell when it is gone. An uninstaller asks questions and starts others to do the
/// work, so what counts is the list of Windows. After ten minutes nobody waits any more.
pub fn uninstall(link: &Link, a: os::apps::App) {
    let link = link.clone();
    thread("uninstall", move || {
        let there = || match &a.remove {
            Remove::Entry(e) => os::apps::listed(e),
            Remove::Steam(_) => os::apps::steam().iter().any(|g| g.id == a.id),
            _ => false,
        };
        let done = match os::apps::uninstall(&a.remove) {
            Ok(false) => return,
            Ok(true) => {
                let mut turns = 0;
                while there() {
                    turns += 1;
                    if turns > 300 {
                        return;
                    }
                    std::thread::sleep(Duration::from_secs(2));
                }
                Ok(())
            }
            Err(e) => Err(e),
        };
        link.send(Msg::Uninstalled(a.id, a.name, done));
    });
}
pub fn describe(link: &Link, exe: String) {
    let link = link.clone();
    thread("name", move || {
        let name = os::wins::describe(&exe);
        link.send(Msg::Name(exe, name));
    });
}
pub fn recent(link: &Link) {
    let link = link.clone();
    thread("recent", move || link.send(Msg::Recent(os::apps::recent(6))));
}
pub fn wallpapers(link: &Link) {
    let link = link.clone();
    thread("wallpapers", move || link.send(Msg::Wallpapers(os::wallpaper::choices(60))));
}

static QUERY: AtomicU64 = AtomicU64::new(0);
pub fn files(link: &Link, query: String) {
    let link = link.clone();
    let turn = QUERY.fetch_add(1, SeqCst) + 1;
    thread("files", move || {
        const MAX: usize = 8;
        // Something else may be typed in the meantime.
        let current = || QUERY.load(SeqCst) == turn;
        let mut hits = os::files::search(&query, MAX).unwrap_or_default();
        if current() {
            link.send(Msg::Files(query.clone(), hits.clone()));
        }
        if hits.len() < MAX && current() {
            let more = os::files::elsewhere(&query, MAX - hits.len());
            if !more.is_empty() && current() {
                hits.extend(more);
                link.send(Msg::Files(query, hits));
            }
        }
    });
}

pub fn weather(link: &Link, t: &Town) {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={:.3}&longitude={:.3}&current=temperature_2m,apparent_temperature,relative_humidity_2m,wind_speed_10m,weather_code,is_day&hourly=temperature_2m,weather_code,precipitation_probability&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=7",
        t.lat, t.lon
    );
    let link = link.clone();
    thread("weather", move || link.send(Msg::Weather(os::web::get(&url).ok().and_then(|j| feeds::weather(&j)))));
}
pub fn towns(link: &Link, name: &str) {
    let lang = if smooth_core::i18n::polish() { "pl" } else { "en" };
    let url = format!("https://geocoding-api.open-meteo.com/v1/search?count=6&language={lang}&name={}", smooth_core::search::encode(name));
    let link = link.clone();
    thread("towns", move || link.send(Msg::Towns(os::web::get(&url).map(|j| feeds::towns(&j)).unwrap_or_default())));
}
/// Calendars from last year to next year; a calendar that cannot be fetched keeps its last copy.
pub fn calendars(link: &Link, urls: Vec<String>, google: Option<String>) {
    let link = link.clone();
    thread("calendars", move || {
        let today = Date::of(os::util::local_now());
        let dir = data_dir().join("calendars");
        let _ = std::fs::create_dir_all(&dir);
        let mut all = vec![];
        for u in &urls {
            let copy = dir.join(format!("{:016x}.ics", hash(u)));
            let text = match os::web::get(u) {
                Ok(t) if t.contains("BEGIN:VCALENDAR") => {
                    let _ = smooth_core::store::write_atomic(&copy, t.as_bytes());
                    t
                }
                _ => std::fs::read_to_string(&copy).unwrap_or_default(),
            };
            all.extend(ics::events(&text, today.add(-60), today.add(370), &to_local));
        }
        if let Some(id) = google {
            let copy = dir.join("google.json");
            let pages = match google_events(&id, today) {
                Ok(p) => {
                    let _ = smooth_core::store::write_atomic(&copy, serde_json::to_string(&p).unwrap_or_default().as_bytes());
                    p
                }
                Err(over) => {
                    if over {
                        link.send(Msg::GoogleOver);
                    }
                    std::fs::read_to_string(&copy).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
                }
            };
            all.extend(pages.iter().flat_map(|p| google::events(p, &to_local).0));
        }
        all.sort_by_key(|e| e.start);
        link.send(Msg::Events(all));
    });
}

/// Where Windows keeps what Google gave: the secret of the client, and what brings new keys.
const CLIENT: &str = "calendar-google-client";
const SIGNED: &str = "calendar-google";
fn google_form(url: &str, body: String) -> Option<(u32, String)> {
    let headers = vec![("Content-Type", "application/x-www-form-urlencoded".to_string())];
    os::web::call(&Request { url: url.into(), headers, body: Some(body) }).ok()
}
/// Pages of events as they came. An error says whether the sign-in is over.
fn google_events(id: &str, today: Date) -> Result<Vec<String>, bool> {
    let signed = os::vault::get(SIGNED).ok_or(true)?;
    let (code, text) = google_form(google::TOKEN, google::refresh(id, &os::vault::get(CLIENT).unwrap_or_default(), &signed)).ok_or(false)?;
    let (key, _) = google::tokens(&text).filter(|_| code == 200).ok_or_else(|| google::over(&text))?;
    let get = |url: String| {
        let r = Request { url, headers: vec![("Authorization", format!("Bearer {key}"))], body: None };
        os::web::call(&r).ok().filter(|a| a.0 == 200).map(|a| a.1).ok_or(false)
    };
    let mut pages = vec![];
    for c in google::calendars(&get(google::LIST.into())?) {
        let mut next = String::new();
        for _ in 0..10 {
            let page = get(google::events_url(&c, today.add(-60), today.add(370), &next))?;
            next = google::events(&page, &|t| t).1;
            pages.push(page);
            if next.is_empty() {
                break;
            }
        }
    }
    Ok(pages)
}
/// The file Google gives with a new client.
pub fn google_file(link: &Link) {
    let link = link.clone();
    thread("google", move || {
        if let Some(p) = crate::pick::client() {
            link.send(Msg::GoogleFile(google::client(&std::fs::read_to_string(p).unwrap_or_default())));
        }
    });
}
/// Opens the browser and waits for it to come back with a yes. An empty secret leaves the saved one.
pub fn google_in(link: &Link, id: String, secret: String) {
    let link = link.clone();
    thread("google", move || link.send(Msg::Google(google_sign(&id, &secret))));
}
fn google_sign(id: &str, secret: &str) -> Result<(), String> {
    let odd = || tr("Windows refused; try again").to_string();
    let door = TcpListener::bind("127.0.0.1:0").map_err(|_| odd())?;
    let port = door.local_addr().map_err(|_| odd())?.port();
    door.set_nonblocking(true).map_err(|_| odd())?;
    let (proof, state) = os::util::secret().zip(os::util::secret()).ok_or_else(odd)?;
    os::util::open(&google::consent(id, port, &os::util::sha256(proof.as_bytes()), &state));
    let said = come_back(&door, &state, Duration::from_secs(300)).ok_or(tr("No answer from the browser in 5 minutes"))?;
    let code = said.map_err(|_| tr("You said no in the browser").to_string())?;
    let secret = if secret.is_empty() { os::vault::get(CLIENT).unwrap_or_default() } else { secret.to_string() };
    let (_, text) = google_form(google::TOKEN, google::exchange(id, &secret, &code, &proof, port)).ok_or(tr("Google cannot be reached"))?;
    let signed = google::tokens(&text).and_then(|t| t.1).ok_or_else(|| google::problem(&text))?;
    os::vault::put(CLIENT, &secret).and_then(|_| os::vault::put(SIGNED, &signed)).map_err(|_| odd())
}
/// The browser comes to our door with the answer. Whoever else knocks is sent away.
fn come_back(door: &TcpListener, state: &str, wait: Duration) -> Option<Result<String, String>> {
    let until = Instant::now() + wait;
    loop {
        if Instant::now() > until {
            return None;
        }
        let Ok((mut s, _)) = door.accept() else {
            std::thread::sleep(Duration::from_millis(200));
            continue;
        };
        let _ = (s.set_nonblocking(false), s.set_read_timeout(Some(Duration::from_secs(3))));
        let mut from = BufReader::new((&s).take(65536));
        let mut line = String::new();
        let _ = from.read_line(&mut line);
        // The rest too: Windows cuts the line when something is left unread, and the browser would show an error.
        let mut rest = String::new();
        while from.read_line(&mut rest).is_ok_and(|n| n > 2) {
            rest.clear();
        }
        let said = google::answer(&line, state);
        let text = match &said {
            Some(Ok(_)) => tr("Done. You can close this page and go back to Smooth."),
            Some(Err(_)) => tr("Smooth was not let in. You can close this page."),
            None => "",
        };
        let _ = write!(
            s,
            "HTTP/1.1 {}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}",
            if said.is_some() { "200 OK" } else { "404 Not Found" },
            text.len()
        );
        if said.is_some() {
            return said;
        }
    }
}
/// Forgets the sign-in here and at Google.
pub fn google_out() {
    thread("google", || {
        let signed = os::vault::get(SIGNED);
        os::vault::forget(SIGNED);
        os::vault::forget(CLIENT);
        let _ = std::fs::remove_file(data_dir().join("calendars").join("google.json"));
        if let Some(t) = signed {
            google_form("https://oauth2.googleapis.com/revoke", format!("token={}", smooth_core::search::encode(&t)));
        }
    });
}
fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3))
}
pub fn github(link: &Link, user: &str) {
    if user.is_empty() || !user.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return;
    }
    let url = format!("https://github.com/users/{user}/contributions");
    let link = link.clone();
    thread("github", move || {
        if let Ok(t) = os::web::get(&url) {
            link.send(Msg::Github(feeds::contributions(&t)));
        }
    });
}

/// Where the status line command leaves what Claude Code told it.
/// Touched whenever Claude Code runs our status line.
pub fn claude_called() -> PathBuf {
    data_dir().join("claude-called")
}
pub fn claude_file() -> PathBuf {
    data_dir().join("claude.json")
}
fn age(p: &std::path::Path) -> Option<i64> {
    Some(p.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64)
}
/// How far the connection to Claude Code has got.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Claude {
    /// It has not run our status line yet.
    #[default]
    Quiet,
    /// It has, but without limits.
    Bare,
    Known,
}
/// A service whose own program is asked in the background, without a window and at no cost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Service {
    Claude,
    Grok,
    Antigravity,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asked {
    Missing,
    /// It gave no answer, which nearly always means that nobody is signed in.
    Silent,
    /// Somebody is, but there are no limits we understand.
    Strange,
    Known,
}
impl Service {
    pub const ALL: [Service; 3] = [Service::Claude, Service::Grok, Service::Antigravity];
    pub fn name(self) -> &'static str {
        match self {
            Service::Claude => "Claude",
            Service::Grok => "Grok",
            Service::Antigravity => "Antigravity",
        }
    }
    pub fn on(self, c: &smooth_core::config::Ai) -> bool {
        match self {
            Service::Claude => c.claude,
            Service::Grok => c.grok,
            Service::Antigravity => c.antigravity,
        }
    }
    /// The package winget knows.
    pub fn package(self) -> &'static str {
        match self {
            Service::Claude => "Anthropic.ClaudeCode",
            Service::Grok => "xAI.GrokBuild",
            Service::Antigravity => "Google.AntigravityCLI",
        }
    }
    fn program(self) -> Option<PathBuf> {
        match self {
            Service::Claude => os::run::find(&["claude.exe", "claude.cmd"]).or_else(claude_of_desktop),
            Service::Grok => os::run::find(&["grok.exe", "grok.cmd"]),
            Service::Antigravity => os::run::find(&["agy.exe", "agy.cmd"]),
        }
    }
    /// What signs in; Antigravity does so whenever it starts.
    fn door(self) -> &'static [&'static str] {
        match self {
            Service::Claude => &["auth", "login"],
            Service::Grok => &["login"],
            Service::Antigravity => &[],
        }
    }
    fn ask(self) -> (Asked, Option<Plan>) {
        let Some(program) = self.program() else { return (Asked::Missing, None) };
        // An empty folder: nothing in it that the program could read.
        let dir = data_dir().join("quiet");
        let _ = std::fs::create_dir_all(&dir);
        let start = |args: &[&str]| {
            let mut c = Command::new(&program);
            c.args(args).current_dir(&dir);
            c
        };
        let get = |args: &[&str]| match os::run::output(&mut start(args), 40) {
            Said::Text(t) => Some(t),
            _ => None,
        };
        let now = os::util::now();
        let plan = match self {
            Service::Claude => {
                const ASK: [&str; 6] = ["-p", "/usage", "--output-format", "stream-json", "--verbose", "--no-session-persistence"];
                // Older ones do not know the last word, which keeps hooks and the like out of this.
                let safe: Vec<&str> = ASK.into_iter().chain(["--safe-mode"]).collect();
                let said = get(&safe).or_else(|| get(&ASK));
                let plan = said.and_then(|t| usage::claude_report(&t, now));
                if plan.is_none() && get(&["auth", "status"]).is_some_and(|t| t.replace(' ', "").contains("\"loggedIn\":true")) {
                    return (Asked::Strange, None);
                }
                plan
            }
            Service::Grok => {
                let said = os::run::talk(&mut start(&["agent", "stdio"]), GROK, 40, |l| l.replace(' ', "").contains("\"id\":2"));
                match said {
                    Said::Text(t) if t.contains("\"error\"") => None,
                    Said::Text(t) => match usage::grok(&t, now) {
                        None => return (Asked::Strange, None),
                        plan => plan,
                    },
                    _ => None,
                }
            }
            Service::Antigravity => {
                let said = [&["usage", "--json"][..], &["-p", "/usage", "--output-format", "json"]].into_iter().filter_map(get).collect::<Vec<_>>();
                match said.iter().find_map(|t| usage::antigravity(t, now)) {
                    None if !said.is_empty() => return (Asked::Strange, None),
                    plan => plan,
                }
            }
        };
        (if plan.is_some() { Asked::Known } else { Asked::Silent }, plan)
    }
    /// Asked again after ten minutes, or two if there was no answer.
    fn limits(self) -> (Asked, Option<Plan>) {
        let mut kept = KEPT[self as usize].lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, how, plan)) = kept.as_ref().filter(|k| k.0.elapsed().as_secs() < if k.1 == Asked::Known { 590 } else { 115 }) {
            return (*how, plan.clone());
        }
        let (how, plan) = self.ask();
        *kept = Some((Instant::now(), how, plan.clone()));
        (how, plan)
    }
}
const GROK: &str =
    concat!(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":1,"clientCapabilities":{}}}"#, "\n", r#"{"jsonrpc":"2.0","id":2,"method":"_x.ai/billing","params":{}}"#, "\n");
type Kept = Mutex<Option<(Instant, Asked, Option<Plan>)>>;
static KEPT: [Kept; 3] = [const { Mutex::new(None) }; 3];

/// The desktop app of Claude brings Claude Code along, in a folder for each version.
fn claude_of_desktop() -> Option<PathBuf> {
    let var = |v: &str| std::env::var_os(v).map(PathBuf::from);
    let store = std::fs::read_dir(var("LOCALAPPDATA")?.join("Packages")).into_iter().flatten().flatten();
    let store = store.filter(|e| e.file_name().to_string_lossy().starts_with("Claude")).map(|e| e.path().join(r"LocalCache\Roaming"));
    let all = var("APPDATA").into_iter().chain(store).filter_map(|d| std::fs::read_dir(d.join(r"Claude\claude-code")).ok()).flatten().flatten();
    let all = all.map(|e| e.path().join("claude.exe")).filter(|p| p.is_file());
    all.max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
}
/// Opens a window in which the program signs in, and waits for its end.
pub fn log_in(link: &Link, s: Service) {
    let link = link.clone();
    thread("sign in", move || {
        let done = match s.program() {
            Some(p) => os::run::console(Command::new(p).args(s.door())).map(drop).map_err(|e| e.to_string()),
            None => Err(tr("The program is gone").to_string()),
        };
        *KEPT[s as usize].lock().unwrap_or_else(|e| e.into_inner()) = None;
        link.send(Msg::Got(s.package(), done));
    });
}
/// Installs a program with winget, in a window that shows how it goes: it may have a question,
/// and Windows only asks for permission in front of a window.
pub fn install(link: &Link, package: &'static str) {
    let link = link.clone();
    thread("install", move || {
        let done = match os::run::find(&["winget.exe"]) {
            None => Err(tr("winget is not on this PC; it comes with “App Installer” from the Microsoft Store").to_string()),
            Some(w) => match os::run::console(Command::new(w).args(["install", "--id", package, "--exact", "--source", "winget"])).map(|c| c as u32) {
                // The last two: it is there already.
                Ok(0 | 0x8A15_002B | 0x8A15_0061) => Ok(()),
                Ok(code) => Err(format!("{} ({code:#x})", tr("The installation did not finish"))),
                Err(e) => Err(e.to_string()),
            },
        };
        for k in &KEPT {
            *k.lock().unwrap_or_else(|e| e.into_inner()) = None;
        }
        link.send(Msg::Got(package, done));
    });
}

/// What the search for limits came upon.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub claude: Claude,
    /// Those that were asked in the background.
    pub asked: Vec<(Service, Asked)>,
    /// Accounts T3 Code knows; `None` when it is not on this PC.
    pub t3: Option<usize>,
    /// Accounts in each source of one's own.
    pub own: Vec<usize>,
}

/// Where T3 Code keeps the state of its providers, one file for each.
fn t3_files() -> Option<Vec<PathBuf>> {
    let dir = std::fs::read_dir(os::agents::root()?.join("caches")).ok()?;
    let mut v: Vec<_> = dir.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "json")).collect();
    v.sort();
    Some(v)
}
pub fn agents(link: &Link) {
    let link = link.clone();
    thread("agents", move || {
        let rows = os::agents::root().and_then(|r| os::agents::read(&r));
        link.send(Msg::Agents(rows.map(|r| smooth_core::agents::agents(&r))));
    });
}
/// Reads the limits the tools left on this computer, and whatever else the settings name.
pub fn limits(link: &Link, cfg: &smooth_core::config::Ai) {
    let (link, cfg) = (link.clone(), cfg.clone());
    thread("limits", move || {
        let f = claude_file();
        let mut all: Vec<Plan> = std::fs::read_to_string(&f).ok().and_then(|t| usage::claude(&t, age(&f)?)).into_iter().collect();
        let claude = match (all.is_empty(), claude_called().exists()) {
            (false, _) => Claude::Known,
            (_, true) => Claude::Bare,
            _ => Claude::Quiet,
        };
        if cfg.codex {
            all.extend(codex());
        }
        // Each takes some seconds, so all at once.
        let asked: Vec<_> = std::thread::scope(|t| {
            let all: Vec<_> = Service::ALL.into_iter().filter(|s| s.on(&cfg)).map(|s| (s, t.spawn(move || s.limits()))).collect();
            all.into_iter().filter_map(|(s, h)| h.join().ok().map(|(how, plan)| (s, how, plan))).collect()
        });
        all.extend(asked.iter().filter_map(|a| a.2.clone()));
        let files = t3_files();
        let mut t3: Vec<Plan> = files.iter().flatten().filter_map(|f| usage::t3(&std::fs::read_to_string(f).ok()?)).collect();
        // It reads all accounts together, so one that stayed behind was removed there.
        let newest = t3.iter().map(|p| p.seen).max().unwrap_or(0);
        t3.retain(|p| p.seen > newest - 86400);
        let mut found = Found { claude, asked: asked.into_iter().map(|a| (a.0, a.1)).collect(), t3: files.map(|_| t3.len()), own: vec![] };
        if cfg.t3 {
            all.extend(t3);
        }
        for s in &cfg.sources {
            let own = match s.starts_with("https://") {
                true => usage::own(&fetched(s), s, os::util::now()),
                false => std::fs::read_to_string(s).map(|t| usage::own(&t, s, age(s.as_ref()).unwrap_or(0))).unwrap_or_default(),
            };
            found.own.push(own.len());
            all.extend(own);
        }
        all = usage::merge(all);
        // Claude and Codex first, accounts of one service together.
        let maker: Vec<String> = all.iter().map(|p| p.maker.clone()).collect();
        all.sort_by_key(|p| match p.id.as_str() {
            "claude" => 0,
            "codex" => 1,
            _ => 2 + maker.iter().position(|m| *m == p.maker).unwrap_or(0),
        });
        link.send(Msg::Limits(all, found));
    });
}
/// A page, asked for at most every five minutes.
fn fetched(url: &str) -> String {
    static KEPT: Mutex<Vec<(String, Instant, String)>> = Mutex::new(vec![]);
    let mut kept = KEPT.lock().unwrap();
    if let Some(k) = kept.iter().find(|k| k.0 == url && k.1.elapsed().as_secs() < 290) {
        return k.2.clone();
    }
    let text = os::web::get(url).unwrap_or_default();
    kept.retain(|k| k.0 != url);
    kept.push((url.into(), Instant::now(), text.clone()));
    text
}
fn codex() -> Option<Plan> {
    use std::io::{Read, Seek, SeekFrom};
    let root = PathBuf::from(std::env::var_os("USERPROFILE")?).join(r".codex\sessions");
    // Year, month, day: the newest folders are the last ones by name.
    let newest = |p: &PathBuf| {
        let mut v: Vec<PathBuf> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect();
        v.sort();
        v.reverse();
        v
    };
    let days = newest(&root).into_iter().take(2).flat_map(|y| newest(&y).into_iter().take(2)).flat_map(|m| newest(&m).into_iter().take(4));
    let mut files: Vec<_> = days.take(6).flat_map(|d| newest(&d)).filter_map(|f| Some((age(&f)?, f))).collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    files.iter().take(5).find_map(|(at, f)| {
        // The limits are repeated all the time, so the end of the file is enough.
        let mut f = std::fs::File::open(f).ok()?;
        let len = f.metadata().ok()?.len();
        f.seek(SeekFrom::Start(len.saturating_sub(512 << 10))).ok()?;
        let mut b = vec![];
        f.read_to_end(&mut b).ok()?;
        usage::codex(&String::from_utf8_lossy(&b), *at)
    })
}

/// `screens`: the ones that need a blurred picture, as id, x, y, width, height.
pub fn wallpaper(link: &Link, main: (i32, i32), screens: Vec<(isize, i32, i32, i32, i32)>) {
    let link = link.clone();
    thread("wallpaper", move || {
        let small = os::wallpaper::pixels(&os::wallpaper::current(main.0, main.1), 320, 180);
        let accent = smooth_core::color::accent(&small.rgba());
        let blurred = screens
            .into_iter()
            .map(|(id, x, y, w, h)| {
                let mut p = os::wallpaper::pixels(&os::wallpaper::current(x + w / 2, y + h / 2), (w / 8).max(1) as u32, (h / 8).max(1) as u32);
                p.blur(9);
                (id, p)
            })
            .collect();
        link.send(Msg::Wallpaper(small, accent, blurred));
    });
}

/// Let the user choose a picture for an app.
pub fn choose_icon(link: &Link, id: String) {
    let link = link.clone();
    thread("icon", move || {
        if let Some(p) = crate::pick::file() {
            link.send(Msg::ChosenIcon(id, p));
        }
    });
}

// Models.

/// What is wrong with an address or a key, in words.
pub fn wrong(b: llm::Bad) -> &'static str {
    match b {
        llm::Bad::Address => tr("That is not a complete address. It begins with https:// or, for this PC, http://"),
        llm::Bad::Open => tr("Over the internet only https:// is safe"),
        llm::Bad::Key => tr("There is something in the key that does not belong there"),
    }
}
fn call(r: Result<llm::Request, llm::Bad>) -> Result<String, String> {
    let r = r.map_err(|b| wrong(b).to_string())?;
    match web::call(&r) {
        Ok((200, text)) => Ok(text),
        Ok((code, text)) => Err(llm::trouble(code, &text)),
        Err(e) => Err(format!("{} ({})", tr("Nobody answers there"), e.message().trim())),
    }
}
fn codex_ready() -> Result<(), String> {
    match codex::signed_in() {
        Some(true) => Ok(()),
        Some(false) => Err(tr("Codex is not signed in. Run “codex login” in a terminal").into()),
        None => Err(tr("Codex is not on this PC").into()),
    }
}
/// The longer side of a picture that is sent; larger ones only cost more.
const SEEN: u32 = 1568;
/// How fast a model at home was last time.
static PACE: Mutex<Option<f32>> = Mutex::new(None);
fn talk(e: &Endpoint, key: &str, text: &str) -> Result<String, String> {
    say(e, key, &[Turn { mine: true, text: text.into() }], None)
}
fn say(e: &Endpoint, key: &str, turns: &[Turn], picture: Option<&str>) -> Result<String, String> {
    let nothing = || tr("The model gave no answer").to_string();
    if e.provider == Provider::Codex {
        codex_ready()?;
        // It takes one text, so the conversation is written down for it.
        let text = match turns {
            [one] => one.text.clone(),
            all => all.iter().map(|t| format!("{}: {}\n\n", if t.mine { "User" } else { "You" }, t.text)).collect(),
        };
        return codex::ask(&e.model, &text, picture.map(std::path::Path::new)).filter(|s| !s.trim().is_empty()).ok_or_else(nothing);
    }
    let png = match picture {
        Some(p) => Some(small_png(p).ok_or_else(|| tr("The picture is gone").to_string())?),
        None => None,
    };
    let began = Instant::now();
    let said = call(llm::chat(e, key, turns, png.as_deref()))?;
    if let Some(n) = llm::written(&said).filter(|_| llm::at_home(e)) {
        *PACE.lock().unwrap() = Some(n as f32 / began.elapsed().as_secs_f32().max(0.001));
    }
    llm::answer(e.provider, &said).filter(|s| !s.is_empty()).ok_or_else(nothing)
}
/// A picture as a PNG that is not larger than need be.
fn small_png(path: &str) -> Option<Vec<u8>> {
    let p = os::image::load(path, SEEN).ok()?;
    let file = std::env::temp_dir().join(format!("smooth-{}-{}.png", std::process::id(), os::util::now()));
    os::image::save_png(&file, &p).ok()?;
    let png = std::fs::read(&file).ok();
    let _ = std::fs::remove_file(&file);
    png
}
/// Go on with a conversation.
pub fn converse(link: &Link, run: u64, e: Endpoint, turns: Vec<Turn>, picture: Option<String>) {
    let link = link.clone();
    thread("ask", move || {
        let key = smooth_platform::vault::get(&e.id).unwrap_or_default();
        link.send(Msg::Said(run, say(&e, &key, &turns, picture.as_deref())));
    });
}
/// See whether an address answers and what models it has, or, with `ask`, whether the model does.
pub fn test_model(link: &Link, run: u64, e: Endpoint, key: String, ask: bool) {
    let link = link.clone();
    thread("model", move || {
        let r = if ask {
            talk(&e, &key, "Reply with one short friendly sentence.").map(|s| (s.chars().take(200).collect::<String>().replace(['\r', '\n'], " "), None))
        } else if e.provider == Provider::Codex {
            codex_ready().map(|_| (tr("Codex is signed in").to_string(), None))
        } else {
            call(llm::list(&e, &key)).and_then(|t| {
                let m = llm::models(&t).ok_or_else(|| tr("Something answers, but not a list of models. Is the address complete?").to_string())?;
                Ok((plural(m.len() as u64, "model", "models", ["model", "modele", "modeli"]), Some(m)))
            })
        };
        link.send(Msg::Tested(run, r));
    });
}
/// Ask which apps belong into a folder. `apps`: ids and names.
pub fn sort_out(link: &Link, folder: usize, words: String, e: Endpoint, apps: Vec<(String, String)>) {
    let link = link.clone();
    thread("sort", move || {
        let r = picks(&e, &words, apps);
        link.send(Msg::Sorted(folder, words, r));
    });
}
/// Let a model say which apps nobody needs in a list.
pub fn rare(link: &Link, e: Endpoint, apps: Vec<(String, String)>) {
    const WORDS: &str = "Things people hardly ever open from the Start menu: settings and maintenance tools, configuration helpers, updaters, drivers, command prompts, tools for databases or developers that come along with something else. Not games, browsers, office, chat, music, creative or AI apps";
    let link = link.clone();
    thread("sort", move || link.send(Msg::Rare(picks(&e, WORDS, apps))));
}
fn picks(e: &Endpoint, words: &str, apps: Vec<(String, String)>) -> Result<Vec<String>, String> {
    let names: Vec<&str> = apps.iter().map(|a| a.1.as_str()).collect();
    let key = smooth_platform::vault::get(&e.id).unwrap_or_default();
    let said = talk(e, &key, &llm::sort_out(words, &names))?;
    let picked = llm::picked(&said, apps.len()).ok_or_else(|| tr("The model answered, but not with a list. Another one may do better").to_string())?;
    Ok(picked.into_iter().map(|i| apps[i].0.clone()).collect())
}

// What the user makes.

/// Ask for the value of a pill. `run`: it is still being made. Without a key the saved one is used.
pub fn own(link: &Link, o: Own, key: Option<String>, run: Option<u64>) {
    let link = link.clone();
    thread("own", move || {
        let r = own_value(&o, key);
        link.send(match run {
            Some(n) => Msg::Tried(n, r),
            None => Msg::Own(o.id, r),
        });
    });
}
fn own_value(o: &Own, key: Option<String>) -> Result<String, String> {
    let text = if own::script(o) {
        match os::run::script(&o.from, 20) {
            os::run::Said::Text(t) => t,
            os::run::Said::Missing => return Err(tr("There is no such file").into()),
            os::run::Said::Failed => return Err(tr("The script ended badly or took too long").into()),
        }
    } else {
        let key = key.or_else(|| os::vault::get(&crate::making::vault_id(o.id))).unwrap_or_default();
        call(own::request(o, &key))?
    };
    own::value(&text, &o.field).ok_or_else(|| tr("An answer came, but this value is not in it").into())
}
/// Let a model make a pill. An address on the internet is tried at once, and the model hears what came
/// of it. A script is never tried here, and nothing at home is asked either.
pub fn make_pill(link: &Link, run: u64, e: Endpoint, words: String) {
    let link = link.clone();
    thread("pill", move || link.send(Msg::Made(run, made(&e, &words))));
}
fn made(e: &Endpoint, words: &str) -> Result<(own::Made, Option<Result<String, String>>), String> {
    let key = os::vault::get(&e.id).unwrap_or_default();
    let language = if smooth_core::i18n::polish() { "Polish" } else { "English" };
    let mut turns = vec![Turn { mine: true, text: own::wish(words, language) }];
    let (mut last, mut heard) = (Err(String::new()), false);
    for _ in 0..3 {
        let said = match say(e, &key, &turns, None) {
            Ok(s) => s,
            Err(t) if turns.len() == 1 => return Err(format!("{} {t}", tr("The model could not be asked:"))),
            Err(_) => break,
        };
        let again = match own::made(&said) {
            Err(Some(why)) if turns.len() == 1 => return Err(why),
            Err(_) => {
                if last.is_err() {
                    let said: String = said.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect();
                    last = Err(format!("{} “{said}…”", tr("The model did not answer with a pill. Try again, or another model. It said:")));
                }
                own::mend("that was not the JSON object", None)
            }
            // What a server answered may have talked the model into it.
            Ok(m) if m.script.is_some() && heard => break,
            Ok(m) if m.script.is_some() || !llm::outside(&m.own.from) => return Ok((m, None)),
            Ok(m) => {
                let came = call(own::request(&m.own, ""));
                let value = came.clone().and_then(|t| own::value(&t, &m.own.field).ok_or_else(|| tr("An answer came, but this value is not in it").into()));
                let Err(trouble) = value else { return Ok((m, Some(value))) };
                last = Ok((m, Some(Err(trouble.clone()))));
                heard |= came.is_ok();
                own::mend(&trouble, came.as_deref().ok())
            }
        };
        turns.extend([Turn { mine: false, text: said }, Turn { mine: true, text: again }]);
    }
    last
}
pub fn choose_script(link: &Link) {
    let link = link.clone();
    thread("script", move || {
        if let Some(p) = crate::pick::script() {
            link.send(Msg::Script(p));
        }
    });
}
pub fn save_theme(link: &Link, text: String) {
    let link = link.clone();
    thread("theme", move || {
        if let Some(p) = crate::pick::theme(true) {
            link.send(Msg::ThemeSaved(std::fs::write(p, text).map_err(|e| e.to_string())));
        }
    });
}
pub fn open_theme(link: &Link) {
    let link = link.clone();
    thread("theme", move || {
        let Some(p) = crate::pick::theme(false) else { return };
        let mut text = String::new();
        // One byte more than allowed is enough to be turned down.
        let r = std::fs::File::open(p).and_then(|f| f.take(theme::LIMIT as u64 + 1).read_to_string(&mut text));
        link.send(Msg::Theme(r.map(|_| text).map_err(|e| e.to_string())));
    });
}
pub fn wish(link: &Link, e: Endpoint, words: String) {
    let link = link.clone();
    thread("wish", move || {
        let key = os::vault::get(&e.id).unwrap_or_default();
        link.send(Msg::Theme(talk(&e, &key, &theme::wish(&words))));
    });
}
/// What is loaded at the server on this PC, and how full the graphics card is.
pub fn local(link: &Link, e: Endpoint) {
    let link = link.clone();
    thread("local", move || {
        let key = os::vault::get(&e.id).unwrap_or_default();
        let r = call(local::look(&e, &key)).and_then(|t| local::loaded(e.provider, &t).ok_or_else(|| tr("The server says it differently from what Smooth knows").into()));
        let (models, trouble) = r.map_or_else(|e| (vec![], Some(e)), |m| (m, None));
        let pace = *PACE.lock().unwrap();
        link.send(Msg::Local(Local { name: e.name, models, trouble, card: os::gpu::memory() }, pace));
    });
}
pub fn stop_model(link: &Link, e: Endpoint, id: String) {
    let link = link.clone();
    thread("stop", move || {
        let key = os::vault::get(&e.id).unwrap_or_default();
        link.send(Msg::Stopped(call(local::stop(&e, &key, &id)).map(|_| ())));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A server that answers so many calls with this, and tells what it was asked.
    fn server(calls: usize, answer: &'static str) -> (String, std::thread::JoinHandle<Vec<String>>) {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", door.local_addr().unwrap());
        let t = std::thread::spawn(move || {
            (0..calls)
                .map(|_| {
                    let mut s = door.accept().unwrap().0;
                    let mut b = vec![0; 4096];
                    let mut n = 0;
                    // To the end, body included: Windows cuts the line when something is left unread.
                    let whole = |t: &str| {
                        let (head, body) = t.split_once("\r\n\r\n")?;
                        let long = head.lines().find_map(|l| l.to_lowercase().strip_prefix("content-length:")?.trim().parse().ok());
                        (body.len() >= long.unwrap_or(0)).then_some(())
                    };
                    while whole(&String::from_utf8_lossy(&b[..n])).is_none() {
                        n += s.read(&mut b[n..]).unwrap();
                    }
                    write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{answer}", answer.len()).unwrap();
                    String::from_utf8_lossy(&b[..n]).into_owned()
                })
                .collect()
        });
        (at, t)
    }
    #[test]
    fn a_sensor_is_read_with_its_key() {
        let (at, t) = server(1, r#"{"state":"21.4","attributes":{"unit":"C"}}"#);
        let o = Own { from: format!("{at}/api/states/sensor.x"), ..Default::default() };
        assert_eq!(own_value(&o, Some("abc".into())).as_deref(), Ok("21.4"));
        let asked = t.join().unwrap().remove(0);
        assert!(asked.starts_with("GET /api/states/sensor.x HTTP/1.1") && asked.contains("Authorization: Bearer abc"), "{asked}");
    }
    #[test]
    fn a_server_tells_what_it_holds() {
        let (at, t) = server(2, r#"{"models":[{"name":"qwen3:latest","size_vram":7}]}"#);
        let e = Endpoint { provider: Provider::Ollama, url: format!("{at}/v1"), ..Default::default() };
        let v = local::loaded(e.provider, &call(local::look(&e, "")).unwrap()).unwrap();
        call(local::stop(&e, "", &v[0].id)).unwrap();
        let asked = t.join().unwrap();
        assert!(asked[0].starts_with("GET /api/ps ") && asked[1].starts_with("POST /api/generate "), "{asked:?}");
    }
    #[test]
    fn the_browser_comes_back() {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let to = door.local_addr().unwrap();
        door.set_nonblocking(true).unwrap();
        let ask = move |path: &str| {
            let mut s = std::net::TcpStream::connect(to).unwrap();
            write!(s, "GET {path} HTTP/1.1\r\nCookie: {}\r\nAccept: */*\r\n\r\n", "x".repeat(9000)).unwrap();
            let mut t = String::new();
            let _ = s.read_to_string(&mut t);
            t
        };
        let t = std::thread::spawn(move || (ask("/favicon.ico"), ask("/?state=s&code=c%2F1")));
        assert_eq!(come_back(&door, "s", Duration::from_secs(20)), Some(Ok("c/1".into())));
        let (icon, done) = t.join().unwrap();
        assert!(icon.starts_with("HTTP/1.1 404") && done.starts_with("HTTP/1.1 200 OK"), "{icon} {done}");
        assert_eq!(come_back(&door, "s", Duration::ZERO), None);
    }
}
