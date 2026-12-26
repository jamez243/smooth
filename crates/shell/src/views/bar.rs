//! The bar: the islands and the pill at rest.
use crate::state::*;
use crate::ui::*;
use smooth_compose::glass::Coat;
use smooth_compose::painter::Shared;
use smooth_compose::Align;
use smooth_core::agents::Phase;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Ai, Count, Detail, DiskShows, Fill, Folder, Idle, Island, Skin};
use smooth_core::date::{countdown, minutes, span, Date};
use smooth_core::feeds::Sky;
use smooth_core::glyphs;
use smooth_core::i18n::{plural, tr, weekday_short};
use smooth_core::tasks::{seats, Seat};
use smooth_core::{rect, Rect};

/// Sizes at the usual height of the bar. The views count in these; everybody else asks for the ones below.
const H: f32 = 40.0;
const PILL_H: f32 = 46.0;
const SLOT: f32 = 42.0;
/// As low as the bar can be with everything on it at its usual size.
const TIGHT: f32 = 34.0;
/// How large the things on the bar are. On a lower bar the space around them gives way first.
pub fn zoom(st: &State) -> f32 {
    let h = st.cfg.bar.height;
    if h < TIGHT {
        h / TIGHT
    } else {
        (h / H).max(1.0)
    }
}
/// The height in the units the views count in.
fn inner(st: &State) -> f32 {
    st.cfg.bar.height / zoom(st)
}
/// How much of the usual space is left: 0 when it is as tight as can be, 1 from the usual height on.
pub fn ease(st: &State) -> f32 {
    (inner(st) - TIGHT) / (H - TIGHT)
}
/// The pill in the same units.
fn pill_inner(st: &State) -> f32 {
    inner(st) + 2.0 + (PILL_H - H - 2.0) * ease(st)
}
pub fn height(st: &State) -> f32 {
    st.cfg.bar.height
}
pub fn pill_height(st: &State) -> f32 {
    pill_inner(st) * zoom(st)
}
/// The room of one app.
pub fn slot(st: &State, i: Island) -> f32 {
    slot_of(st, i) * zoom(st)
}
fn slot_of(st: &State, i: Island) -> f32 {
    SLOT + st.cfg.bar.skin(i).space
}
/// As wide as the rings of the AI limits.
pub const PADDING: f32 = 40.0;
/// The sprite of the mark, among those of the apps.
const START: &str = "start:";
const SHOT_GAP: f32 = 6.0;
pub const SHOT_ROUND: f32 = 10.0;
pub const CODE_SIZE: (f32, f32) = (400.0, 196.0);

/// Lays things out from left to right. Without a painter it only measures.
struct Flow<'u, 'a, 'p> {
    ui: Option<&'u mut Ui<'a, 'p>>,
    sh: &'u Shared,
    c: Palette,
    x: f32,
    h: f32,
}
impl<'a, 'p> Flow<'_, 'a, 'p> {
    fn add(&mut self, w: f32, f: impl FnOnce(&mut Ui<'a, 'p>, Rect)) {
        let r = rect(self.x, 0.0, w, self.h);
        if let Some(ui) = &mut self.ui {
            f(ui, r);
        }
        self.x += w;
    }
    fn gap(&mut self, w: f32) {
        self.x += w;
    }
    fn text(&mut self, s: &str, size: f32, weight: u16, col: Color) {
        self.sized(s, s, size, weight, col);
    }
    /// Text in the space `like` would take, so that the island does not twitch with every digit.
    fn sized(&mut self, s: &str, like: &str, size: f32, weight: u16, col: Color) {
        let w = self.sh.measure(s, size, weight, None).0.max(self.sh.measure(like, size, weight, None).0).ceil() + 1.0;
        self.add(w, |ui, r| ui.text(s, r, size, weight, col));
    }
    fn icon(&mut self, glyph: char, size: f32, col: Color) {
        self.add(size + 2.0, |ui, r| ui.p.icon(glyph, r, size, col));
    }
}

/// The colour an island was given, or that of the theme.
fn paint(st: &State, skin: &Skin) -> Color {
    Color::parse(&skin.colour).unwrap_or(st.pal.accent)
}
/// The colours of what is on an island: readable on the one behind it, and with its own highlight.
pub fn palette(st: &State, skin: &Skin) -> Palette {
    let mut p = st.pal;
    if skin.fill == Fill::Colour {
        let back = paint(st, skin);
        let ink = if back.contrast(Color::WHITE) >= 3.0 { Color::WHITE } else { smooth_core::color::rgb(0x16181d) };
        p = Palette { text: ink, dim: ink.alpha(0.78), faint: ink.alpha(0.55), track: ink.alpha(0.2), glow: ink.alpha(0.16), accent: ink, on_accent: back, ..p };
    }
    p.glow = match Color::parse(&skin.hover) {
        _ if !skin.highlight => p.glow.alpha(0.0),
        Some(c) => c.alpha(0.42),
        None => p.glow,
    };
    p
}
pub fn coat(st: &State, i: Island) -> Option<Coat> {
    let skin = st.cfg.bar.skin(i);
    let own = Color::parse(&skin.colour);
    Some(match skin.fill {
        Fill::Glass => return None,
        Fill::Shade => Coat { tint: Some(own.map_or(if st.pal.dark { Color::BLACK.alpha(0.42) } else { Color::WHITE.alpha(0.55) }, |c| c.alpha(0.45))), rim: None },
        Fill::Colour => Coat { tint: Some(paint(st, &skin)), rim: Some(st.pal.rim) },
        Fill::Outline => Coat { tint: None, rim: Some(own.unwrap_or(st.pal.dim)) },
        Fill::None => Coat { tint: None, rim: None },
    })
}
/// A picture somebody chose: a sign, or an image of their own.
pub fn chosen(st: &State, icon: &str, size: f32, col: Color) -> Option<Drawn> {
    match glyphs::picture(icon) {
        Some(path) => st.icon(path).map(|b| Drawn::Icon(b, 1.0)),
        None => glyphs::find(icon).map(|g| Drawn::Glyph(g, size, col)),
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32) {
    let (h, z) = (if i == Island::Pill { pill_inner(st) } else { inner(st) }, zoom(st));
    let mut f = Flow { ui: None, sh, c: st.pal, x: 0.0, h };
    island(&mut f, st, ctx, i);
    ((f.x * z).ceil(), h * z)
}
pub fn draw(ui: &mut Ui, i: Island) {
    ui.c = palette(ui.st, &ui.st.cfg.bar.skin(i));
    let (st, ctx, c, h) = (ui.st, ui.ctx, ui.c, ui.p.area().h);
    if let Island::Padding(_) = i {
        let s = ui.spot(ui.p.area(), tr("Blank space"), 0.0, Act::None);
        s.alt = Act::Open(What::Menu(Menu::Space(i)));
        s.glow = None;
        return;
    }
    let sh = ui.p.shared();
    if let Some(whole) = whole(st, i) {
        let a = ui.p.area();
        let s = ui.spot(a, &whole.0, a.h / 2.0, whole.1);
        s.alt = Act::Open(What::Menu(Menu::Bar(Some(i))));
        s.detail = detail(st, i);
        s.take = st.shot.map(|s| s.id).filter(|_| i == Island::Pill && st.pill() == Pill::Shot);
        // Without words on it, it says them when pointed at.
        s.tip = (i == Island::Ai && st.cfg.ai.detail == Detail::Rings).then(|| s.detail.clone());
    }
    island(&mut Flow { ui: Some(ui), sh, c, x: 0.0, h }, st, ctx, i);
}

/// What an island says, in words.
fn detail(st: &State, i: Island) -> String {
    let s = &st.stats;
    match i {
        Island::Memory if s.mem_total > 0 => format!("{}, {}", percent(s.mem_used as f32 / s.mem_total as f32), bytes(s.mem_used)),
        Island::Cpu => percent(s.cpu),
        Island::Disk => s.disks.first().map_or(String::new(), |d| match st.cfg.bar.disk {
            DiskShows::Free => format!("{}: {} {}", d.letter, bytes(d.free), tr("free")),
            DiskShows::Used => format!("{}: {} {}", d.letter, percent(full(d)), tr("full")),
            DiskShows::Activity => format!("{}: {} {}", d.letter, percent(d.busy), tr("active")),
        }),
        Island::Network => format!("{} {}, {} {}", tr("Download"), speed(s.down), tr("Upload"), speed(s.up)),
        Island::Ai => {
            let all: Vec<_> = on_bar(st).map(|(p, w)| format!("{} {}", p.name, percent(st.cfg.ai.shown(w.used / 100.0)))).collect();
            let what = if st.cfg.ai.count == Count::Left && !all.is_empty() { format!("{} ", tr("Left:")) } else { String::new() };
            what + &all.join(", ")
        }
        Island::ScreenTime => span(st.screen.total(Date::of(st.now))),
        Island::Own(id) => super::making::find(st, id).map_or(String::new(), |o| super::making::shown(st, o)),
        Island::Model => super::making::model_line(st).0,
        Island::Chat if st.talk.waits.is_some() => tr("Thinking…").into(),
        Island::Chat => st.cfg.models.chosen().map_or(String::new(), |m| m.name.clone()),
        Island::Weather => st.weather.as_ref().map_or(String::new(), |w| format!("{}, {}", degrees(st, w.temp), super::widgets::sky_name(w.sky))),
        _ => String::new(),
    }
}

/// Islands that are one big button: what they are called and what they open.
fn whole(st: &State, i: Island) -> Option<(String, Act)> {
    let w = |s: &'static str| Some((tr(s).to_string(), Act::Toggle(What::Widget(i))));
    match i {
        Island::Pill => Some(match st.pill() {
            Pill::Toast => {
                let t = st.toast.as_ref()?;
                (
                    format!("{}: {}. {}", t.note.app, t.note.title, t.note.body),
                    match &t.to {
                        To::Sender => Act::NoteOpen(t.note.id),
                        To::Thread(id) => Act::Agent(id.clone()),
                        To::Update => Act::Open(What::Update),
                        To::Answer => Act::Open(What::Ask),
                        To::Chat(id) => Act::Chat(*id),
                        To::Brief => Act::Ask(About::Brief),
                        To::Versions => Act::Open(What::Settings(Page::About)),
                        To::Own => Act::Open(What::Settings(Page::Own)),
                    },
                )
            }
            Pill::Agents => match st.busy_agents()[..] {
                [a] => (format!("{}: {}", a.title, doing(a.phase)), Act::Agent(a.id.clone())),
                _ => ("T3 Code".into(), st.t3().map_or(Act::Toggle(What::Home), |a| Act::App(a.id.clone()))),
            },
            Pill::Shot => (tr("Screenshot").into(), Act::Open(What::Shot)),
            Pill::Code => (format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode),
            Pill::Next(_) => (tr("Calendar").into(), Act::Toggle(What::Calendar)),
            Pill::Media => (st.track.as_ref().map(|t| format!("{} – {}", t.title, t.artist))?, Act::Toggle(What::Home)),
            _ => (tr("Home").to_string(), Act::Toggle(What::Home)),
        }),
        Island::Memory => w("Memory"),
        Island::Cpu => w("Processor"),
        Island::Disk => w("Disks"),
        Island::Network => w("Network"),
        Island::Ai => w("AI limits"),
        Island::Github => w("GitHub"),
        Island::ScreenTime => w("Screen time"),
        Island::Wallpaper => w("Wallpaper"),
        Island::Model => w("Local model"),
        Island::Chat => Some((tr("Ask").into(), Act::Toggle(What::Ask))),
        Island::Weather => st.weather.as_ref().map(|_| (tr("Weather").into(), Act::Toggle(What::Weather))),
        Island::Own(id) => Some((super::making::find(st, id)?.name.clone(), Act::Toggle(What::Widget(i)))),
        Island::Status | Island::Apps | Island::Folders | Island::Tray | Island::Padding(_) => None,
    }
}

/// The AI accounts on the bar, each with the limit that stands for it.
fn on_bar(st: &State) -> impl Iterator<Item = (&smooth_core::usage::Plan, smooth_core::usage::Window)> {
    let seats = smooth_core::usage::seats(&st.cfg.ai, &st.accounts);
    st.accounts.iter().zip(seats).filter(|x| x.1 == smooth_core::config::Seat::Bar).filter_map(|(p, _)| Some((p, p.main(st.cfg.ai.number, utc(st))?)))
}

pub fn percent(v: f32) -> String {
    format!("{}%", (v.clamp(0.0, 1.0) * 100.0).round() as u32)
}
pub fn load_color(c: &Palette, v: f32) -> Color {
    if v > 0.92 {
        c.bad
    } else if v > 0.8 {
        c.warn
    } else {
        c.accent
    }
}
/// The empty part next to it. That is all there is to see of a limit with nothing left, so it has to say so.
pub fn load_track(c: &Palette, v: f32) -> Color {
    if v > 0.8 {
        load_color(c, v).alpha(0.3)
    } else {
        c.track
    }
}
/// How far a limit is used, in words.
pub fn limit(ai: &Ai, used: f32) -> String {
    let p = percent(ai.shown(used / 100.0));
    match ai.count {
        Count::Left => tr("{} left").replace("{}", &p),
        Count::Used => p,
    }
}
pub fn speed(v: f64) -> String {
    format!("{}/s", bytes(v as u64))
}

/// How much of a disk is taken.
fn full(d: &smooth_platform::stats::Disk) -> f32 {
    if d.total > 0 {
        1.0 - d.free as f32 / d.total as f32
    } else {
        0.0
    }
}
fn gauge(f: &mut Flow, v: f32, glyph: char) {
    let c = f.c;
    f.add(24.0, |ui, r| {
        ui.p.ring(r.cx(), r.cy(), 11.0, 2.4, v, load_color(&c, v), c.track);
        ui.p.icon(glyph, r, 10.0, c.dim);
    });
}

pub fn sky_glyph(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => "☀️",
        Sky::Clear => "🌙",
        Sky::Partly if day => "⛅",
        Sky::Partly | Sky::Cloudy => "☁️",
        Sky::Fog => "🌫️",
        Sky::Rain => "🌧️",
        Sky::Snow => "🌨️",
        Sky::Storm => "⛈️",
    }
}
pub fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{}°", t.round() as i32)
}
pub fn net_glyph(st: &State) -> char {
    let n = &st.net;
    if n.name.is_empty() {
        g::OFFLINE
    } else if n.wireless {
        g::WIFI[n.bars.min(4) as usize]
    } else {
        g::ETHERNET
    }
}
pub fn volume_glyph(st: &State) -> char {
    if st.sound.muted {
        g::MUTE
    } else {
        loudness(st.sound.volume)
    }
}
fn loudness(v: f32) -> char {
    match (v * 100.0) as u32 {
        0 => g::VOLUME[0],
        1..=33 => g::VOLUME[1],
        34..=66 => g::VOLUME[2],
        _ => g::VOLUME[3],
    }
}
pub fn battery_glyph(b: &smooth_platform::power::Battery) -> char {
    let i = (b.percent as usize + 5) / 10;
    if b.plugged {
        g::CHARGING[i.min(10)]
    } else {
        g::BATTERY[i.min(10)]
    }
}

fn sky(f: &mut Flow, st: &State, w: &smooth_core::feeds::Weather) {
    let c = f.c;
    f.text(sky_glyph(w.sky, w.day), 14.0, 400, c.text);
    f.gap(5.0);
    f.text(&degrees(st, w.temp), 13.0, 600, c.text);
}
fn island(f: &mut Flow, st: &State, ctx: Ctx, i: Island) {
    let c = f.c;
    let day = Date::of(st.now);
    match i {
        Island::Pill => return pill(f, st),
        Island::Apps => return apps(f, st, ctx),
        Island::Folders => return folders(f, st),
        Island::Tray => return tray(f, st),
        Island::Padding(_) => return f.gap(PADDING),
        Island::Status => {
            let mut lead = match by_tray(st) {
                true if st.cfg.bar.full => 4.0,
                true => 11.0,
                false => 9.0,
            };
            if !by_tray(st) {
                f.gap(6.0);
            }
            let mut chunk = |f: &mut Flow, label: &str, detail: String, act: Act, draw: &mut dyn FnMut(&mut Flow)| {
                let from = f.x;
                // The clickable area goes under what is drawn, so reserve it first.
                f.gap(std::mem::replace(&mut lead, 9.0));
                draw(f);
                f.gap(9.0);
                let r = rect(from, 4.0, f.x - from, f.h - 8.0);
                if let Some(ui) = &mut f.ui {
                    let s = ui.spot(r, label, 16.0, act);
                    s.alt = Act::Open(What::Menu(Menu::Bar(Some(i))));
                    s.detail = detail;
                }
            };
            if let Some(w) = st.weather.as_ref().filter(|_| !st.cfg.bar.order.contains(&Island::Weather)) {
                chunk(f, tr("Weather"), degrees(st, w.temp), Act::Toggle(What::Weather), &mut |f| sky(f, st, w));
            }
            let now = format!("{}, {}", if st.net.name.is_empty() { tr("Not connected") } else { &st.net.name }, percent(st.sound.volume));
            chunk(f, tr("Quick settings"), now, Act::Toggle(What::Quick(Quick::Main)), &mut |f| {
                if !st.in_use.microphone.is_empty() {
                    f.icon(g::MIC, 13.0, c.warn);
                    f.gap(7.0);
                }
                if !st.in_use.camera.is_empty() {
                    f.icon(g::CAMERA, 13.0, c.good);
                    f.gap(7.0);
                }
                f.icon(net_glyph(st), 15.0, if st.net.online { c.text } else { c.dim });
                f.gap(8.0);
                f.icon(volume_glyph(st), 15.0, if st.sound.muted { c.dim } else { c.text });
                if let Some(b) = &st.battery {
                    f.gap(8.0);
                    f.icon(battery_glyph(b), 17.0, if b.percent <= 10 && !b.plugged { c.bad } else { c.text });
                    f.gap(3.0);
                    f.sized(&format!("{}%", b.percent), "88%", 12.5, 400, c.dim);
                }
            });
            let now = smooth_core::i18n::long_date(day) + ", " + &st.clock(minutes(st.now));
            chunk(f, tr("Calendar"), now, Act::Toggle(What::Calendar), &mut |f| {
                f.text(&format!("{} {}", weekday_short(day.weekday()), day.d), 13.0, 400, c.dim);
                f.gap(7.0);
                f.sized(&st.clock(minutes(st.now)), &st.clock(20 * 60), 13.5, 600, c.text);
            });
            f.gap(6.0);
            return;
        }
        _ => {}
    }
    f.gap(10.0);
    // A sign of one's own takes the place of the usual one, or comes first where there is none.
    let own = glyphs::find(&st.cfg.bar.skin(i).icon);
    let sign = |usual: char| own.unwrap_or(usual);
    let rings = i == Island::Ai && st.cfg.ai.detail == Detail::Rings;
    if let Some(g) = own.filter(|_| matches!(i, Island::Network | Island::ScreenTime | Island::Ai) && !rings) {
        f.icon(g, 14.0, c.dim);
        f.gap(8.0);
    }
    // Room only between two parts that are both there.
    let mut any = false;
    let mut part = |f: &mut Flow, part: &str, gap: f32| {
        let on = st.cfg.bar.has(i, part);
        if on {
            f.gap(if any { gap } else { 0.0 });
            any = true;
        }
        on
    };
    match i {
        Island::Memory => {
            let s = &st.stats;
            let v = if s.mem_total > 0 { s.mem_used as f32 / s.mem_total as f32 } else { 0.0 };
            if part(f, "ring", 0.0) {
                gauge(f, v, sign(g::MEMORY));
            }
            if part(f, "number", 8.0) {
                f.sized(&percent(v), "88%", 13.0, 600, c.text);
            }
            if part(f, "amount", 6.0) {
                f.sized(&bytes(s.mem_used), &bytes(s.mem_total), 12.5, 400, c.dim);
            }
        }
        Island::Cpu => {
            let v = st.stats.cpu;
            if part(f, "icon", 0.0) {
                f.icon(sign(g::CPU), 15.0, c.dim);
            }
            if part(f, "number", 7.0) {
                f.sized(&percent(v), "88%", 13.0, 600, c.text);
            }
            if part(f, "graph", 8.0) {
                f.add(52.0, |ui, r| {
                    let mut h: Vec<f32> = st.cpu.iter().copied().collect();
                    while h.len() < 30 {
                        h.insert(0, 0.0);
                    }
                    ui.p.chart(rect(r.x, r.cy() - 9.0, r.w, 18.0), &h[h.len() - 30..], 1.6, load_color(&c, v), true);
                });
            }
        }
        Island::Disk => {
            let d = st.stats.disks.first().cloned().unwrap_or_default();
            match st.cfg.bar.disk {
                DiskShows::Free => {
                    if part(f, "ring", 0.0) {
                        gauge(f, full(&d), sign(g::DISK));
                    }
                    if part(f, "number", 8.0) {
                        f.text(&bytes(d.free), 13.0, 600, c.text);
                        f.gap(5.0);
                        f.text(tr("free"), 12.5, 400, c.dim);
                    }
                }
                DiskShows::Used | DiskShows::Activity => {
                    let v = if st.cfg.bar.disk == DiskShows::Used { full(&d) } else { d.busy };
                    if part(f, "ring", 0.0) {
                        gauge(f, v, sign(g::DISK));
                    }
                    if part(f, "number", 8.0) {
                        f.sized(&percent(v), "88%", 13.0, 600, c.text);
                    }
                }
            }
        }
        Island::Network => {
            for (name, glyph, v) in [("download", "↓", st.stats.down), ("upload", "↑", st.stats.up)] {
                if part(f, name, 8.0) {
                    f.text(glyph, 13.0, 600, c.accent);
                    f.gap(4.0);
                    f.sized(&speed(v), "88.8 MB/s", 12.5, 400, c.text);
                }
            }
        }
        Island::Ai => {
            let mut any = false;
            let cfg = &st.cfg.ai;
            if cfg.detail == Detail::Rings && on_bar(st).next().is_some() {
                // One small thing, quiet until a limit is nearly used up. The rest is a click away.
                f.x = (f.h - 24.0) / 2.0;
                f.add(24.0, |ui, r| {
                    for (i, (_, w)) in on_bar(st).take(3).enumerate() {
                        let v = w.used / 100.0;
                        ui.p.ring(r.cx(), r.cy(), 10.6 - 3.7 * i as f32, 2.3, cfg.shown(v), if v > 0.8 { load_color(&c, v) } else { c.dim }, load_track(&c, v));
                    }
                });
                f.x += (f.h - 24.0) / 2.0;
                return;
            }
            for (p, w) in on_bar(st) {
                let v = w.used / 100.0;
                let shown = cfg.shown(v);
                f.gap(if any { 12.0 } else { 0.0 });
                any = true;
                f.add(20.0, |ui, r| ui.p.ring(r.cx(), r.cy(), 8.5, 3.0, shown, load_color(&c, v), load_track(&c, v)));
                f.gap(7.0);
                if cfg.detail == Detail::Names {
                    f.text(&p.name, 12.5, 400, c.dim);
                    f.gap(5.0);
                }
                f.sized(&percent(shown), "88%", 13.0, 600, c.text);
            }
            if !any {
                f.icon(g::BOLT, 14.0, c.dim);
                f.gap(7.0);
                f.text(tr("AI limits"), 12.5, 400, c.dim);
            }
        }
        Island::Github => {
            let today = st.github.iter().find(|d| d.0 == day).map_or(0, |d| d.2);
            if part(f, "icon", 0.0) {
                f.icon(sign(g::CODE), 14.0, c.dim);
            }
            if part(f, "number", 8.0) {
                f.text(&today.to_string(), 13.0, 600, c.text);
                f.gap(5.0);
                f.text(tr("today"), 12.5, 400, c.dim);
            }
            let days = if part(f, "week", 9.0) { 7 } else { 0 };
            for i in (0..days).rev() {
                let level = st.github.iter().find(|d| d.0 == day.add(-i)).map_or(0, |d| d.1);
                f.add(10.0, |ui, r| ui.p.fill(r.center(10.0, 10.0), 3.0, level_color(&c, level)));
                f.gap(if i > 0 { 3.0 } else { 0.0 });
            }
        }
        Island::ScreenTime => {
            if part(f, "apps", 0.0) {
                for (id, _) in st.screen.top(day, 3) {
                    f.add(20.0, |ui, r| ui.picture(&IconRef::App(id), r.center(20.0, 20.0)));
                    f.gap(3.0);
                }
            }
            if part(f, "time", 5.0) {
                f.text(&span(st.screen.total(day)), 13.0, 600, c.text);
            }
        }
        Island::Model => {
            let (name, card) = super::making::model_line(st);
            if part(f, "icon", 0.0) {
                f.icon(sign(g::ROBOT), 15.0, c.dim);
            }
            if part(f, "name", 7.0) {
                f.text(&name, 13.0, 600, if st.local.as_ref().is_some_and(|l| !l.models.is_empty()) { c.text } else { c.dim });
            }
            if part(f, "graphics", 6.0) {
                // Not every card tells.
                card.iter().for_each(|p| f.sized(p, "88%", 12.5, 400, c.dim));
            }
        }
        Island::Weather => {
            f.gap(4.0);
            st.weather.iter().for_each(|w| sky(f, st, w));
            f.gap(4.0);
        }
        Island::Chat => {
            f.icon(sign(g::CHAT), 15.0, c.accent);
            f.gap(7.0);
            let name = || st.cfg.models.chosen().map_or(tr("Ask").into(), |m| format!("{} {}", tr("Ask"), m.name.chars().take(20).collect::<String>()));
            f.text(&if st.talk.waits.is_some() { tr("Thinking…").into() } else { name() }, 13.0, 600, c.text);
        }
        Island::Own(id) => {
            let Some(o) = super::making::find(st, id) else { return };
            match own {
                Some(g) => f.icon(g, 14.0, c.dim),
                None => f.text(&o.name.chars().take(20).collect::<String>(), 12.5, 400, c.dim),
            }
            f.gap(7.0);
            let bad = st.readings.get(&id).is_some_and(|r| r.trouble.is_some());
            f.text(&super::making::shown(st, o), 13.0, 600, if bad { c.dim } else { c.text });
        }
        Island::Wallpaper => {
            f.x = 5.0;
            f.add(74.0, |ui, r| {
                let r = r.inset(0.0, 5.0);
                match &st.wallpaper {
                    Some(b) => ui.p.image(b, r, r.h / 2.0, 1.0),
                    None => ui.p.fill(r, r.h / 2.0, c.track),
                }
            });
            f.gap(5.0);
            return;
        }
        _ => {}
    }
    f.gap(14.0);
}

/// Seconds since 1970 in UTC; the state keeps local time.
pub fn utc(_: &State) -> i64 {
    smooth_platform::util::now()
}
pub fn level_color(c: &Palette, level: u8) -> Color {
    match level {
        0 => c.track,
        n => c.accent.alpha([0.35, 0.55, 0.78, 1.0][(n as usize - 1).min(3)]),
    }
}

/// Whether there is anything to show of an island that is switched on.
pub fn present(st: &State, i: Island) -> bool {
    match i {
        Island::Folders => apart(st).next().is_some(),
        Island::Weather => st.weather.is_some(),
        _ => true,
    }
}
/// The folders on an island of their own.
fn apart(st: &State) -> impl Iterator<Item = usize> + '_ {
    st.cfg.bar.folders.iter().enumerate().filter(|f| f.1.among.is_none()).map(|f| f.0)
}
/// The folders among the pinned apps, and after how many of them.
pub fn among(st: &State) -> Vec<(usize, usize)> {
    st.cfg.bar.folders.iter().enumerate().filter_map(|(n, f)| Some((n, f.among?))).collect()
}
/// The island a folder is on.
pub fn folder_home(st: &State, n: usize) -> Island {
    if st.cfg.bar.folders.get(n).is_some_and(|f| f.among.is_some()) {
        Island::Apps
    } else {
        Island::Folders
    }
}
/// The place of the Start button on the island of the apps.
pub fn start_button(st: &State, apps: Rect) -> Rect {
    rect(apps.x + 5.0 * zoom(st), apps.y, slot(st, Island::Apps), apps.h)
}
/// The place of a folder on its island.
pub fn folder_button(st: &State, ctx: Ctx, island: Rect, n: usize) -> Rect {
    let on = folder_home(st, n);
    let at = if on == Island::Apps {
        1 + seats(&st.tasks_on(ctx.monitor), ctx.apps, &among(st)).iter().position(|s| *s == Seat::Folder(n)).unwrap_or(0)
    } else {
        apart(st).position(|m| m == n).unwrap_or(0)
    };
    rect(island.x + 5.0 * zoom(st) + at as f32 * slot(st, on), island.y, slot(st, on), island.h)
}

/// The picture of a folder: the one it was given, or the apps in it.
pub fn folder_tile(st: &State, c: &Palette, f: &Folder) -> Drawn {
    let one = |id: &String| {
        let key = st.cfg.bar.icons.get(id).unwrap_or(id);
        st.icon(key).map_or_else(|| Drawn::Letter(st.app_name(id)), |b| Drawn::Icon(b, 1.0))
    };
    let own = chosen(st, &f.icon, 16.0, c.text);
    // A picture of one's own needs no tile around it.
    if let (Some(Drawn::Icon(..)), true) = (&own, own.is_some()) {
        return own.unwrap();
    }
    let kids = match own {
        Some(d) => vec![d],
        None if f.apps.is_empty() => vec![Drawn::Glyph(g::FOLDER, 14.0, c.dim)],
        None => f.apps.iter().take(4).map(one).collect(),
    };
    Drawn::Tile(c.track, kids)
}

fn folder(f: &mut Flow, st: &State, on: Island, n: usize) {
    let c = f.c;
    let Some(folder) = st.cfg.bar.folders.get(n) else { return };
    f.add(slot_of(st, on), |ui, r| {
        let a = r.center(30.0, 30.0);
        let key = format!("folder:{n}");
        ui.out.sprites.push(Sprite { key: key.clone(), r: a, draw: folder_tile(st, &c, folder), magnify: true });
        let s = ui.spot(r.center(38.0, 34.0), &folder.name, 11.0, Act::Toggle(What::Folder(n)));
        s.alt = Act::Open(What::Menu(Menu::Folder(n)));
        s.tip = Some(folder.name.clone());
        s.drag = folder.among.is_some().then(|| key.clone());
        s.pic = Some(key);
    });
}
fn folders(f: &mut Flow, st: &State) {
    f.gap(5.0);
    apart(st).for_each(|n| folder(f, st, Island::Folders, n));
    f.gap(5.0);
}

/// Whether the network stands right after the icons: then they are one row.
pub fn by_tray(st: &State) -> bool {
    let part = st.cfg.bar.part(st.cfg.bar.side(Island::Status));
    let shown: Vec<_> = part.into_iter().filter(|i| present(st, *i)).collect();
    shown.windows(2).any(|w| w == [Island::Tray, Island::Status])
}
/// The icons that were pinned, and the way to all of them.
fn tray(f: &mut Flow, st: &State) {
    let c = f.c;
    f.gap(6.0);
    f.add(28.0, |ui, r| {
        let top = st.cfg.bar.edge == smooth_core::config::Edge::Top;
        let own = glyphs::find(&st.cfg.bar.skin(Island::Tray).icon);
        ui.p.icon(own.unwrap_or(if top { g::DOWN } else { g::UP }), r, if own.is_some() { 15.0 } else { 11.0 }, c.dim);
        let s = ui.spot(r.center(28.0, 32.0), tr("All background icons"), 11.0, Act::Toggle(What::Widget(Island::Tray)));
        s.alt = Act::Open(What::Menu(Menu::Bar(Some(Island::Tray))));
        s.tip = Some(tr("All background icons").into());
    });
    for i in super::extras::on_bar(st) {
        f.add(30.0 + st.cfg.bar.skin(Island::Tray).space, |ui, r| {
            let key = format!("tray:{i}");
            let icon = ui.st.icon(&key).map_or_else(|| Drawn::Letter(String::new()), |b| Drawn::Icon(b, 1.0));
            let s = super::extras::tray_spot(ui, i, r.center(30.0, 32.0));
            (s.pic, s.drag) = (Some(key.clone()), Some(key.clone()));
            ui.out.sprites.push(Sprite { key, r: r.center(16.0, 16.0), draw: icon, magnify: true });
        });
    }
    // The icons have their space within, which is enough where no round end follows.
    if !(st.cfg.bar.full && by_tray(st)) {
        f.gap(2.0);
    }
}

fn apps(f: &mut Flow, st: &State, ctx: Ctx) {
    let c = f.c;
    // A low bar has no room for large ones.
    let icon = st.cfg.bar.icon_size.min(inner(st) - 8.0);
    f.gap(5.0);
    f.add(slot_of(st, Island::Apps), |ui, r| {
        let a = r.center(36.0, 32.0);
        let draw = chosen(st, &st.cfg.bar.skin(Island::Apps).icon, 20.0, c.text).unwrap_or(Drawn::Mark);
        ui.out.sprites.push(Sprite { key: START.into(), r: a.center(icon, icon), draw, magnify: true });
        let s = ui.spot(a, tr("Start"), 11.0, Act::Toggle(What::Start));
        s.alt = Act::Open(What::Menu(Menu::Start));
        s.pic = Some(START.into());
    });
    let tasks = st.tasks_on(ctx.monitor);
    let n = tasks.len().min(ctx.apps);
    for seat in seats(&tasks, n, &among(st)) {
        let t = match seat {
            Seat::Folder(n) => {
                folder(f, st, Island::Apps, n);
                continue;
            }
            Seat::App(i) => &tasks[i],
        };
        f.add(slot_of(st, Island::Apps), |ui, r| {
            let name = st.app_name(&t.id);
            let on = t.windows.contains(&st.active);
            let alert = st.alert(t);
            let open = if t.windows.is_empty() { String::new() } else { format!(", {}", plural(t.windows.len() as u64, "window", "windows", ["okno", "okna", "okien"])) };
            let s = ui.spot(r.center(38.0, 34.0), &format!("{name}{open}"), 11.0, Act::App(t.id.clone()));
            s.alt = Act::Open(What::Menu(Menu::App(t.id.clone())));
            s.tip = Some(name.clone());
            s.drag = Some(t.id.clone());
            s.pic = s.drag.clone();
            // The dot below it needs its place on a low bar too.
            let icon = rect(r.cx() - icon / 2.0, r.cy() - icon / 2.0 - 2.0 + ease(st), icon, icon);
            let key = st.cfg.bar.icons.get(&t.id).unwrap_or(&t.id);
            // Windows knows nothing of our own window, and would draw an empty page.
            let draw = match ui.st.icon(key).filter(|_| Desk::by_id(key).is_none()) {
                Some(b) => Drawn::Icon(b, 1.0),
                None => Desk::by_id(key).map_or(Drawn::Letter(name), |d| Drawn::Glyph(d.glyph(), 20.0, c.text)),
            };
            ui.out.sprites.push(Sprite { key: t.id.clone(), r: icon, draw, magnify: true });
            if !t.windows.is_empty() {
                let w = if on {
                    16.0
                } else if t.windows.len() > 1 {
                    9.0
                } else {
                    4.0
                };
                let col = if alert {
                    c.warn
                } else if on {
                    c.accent
                } else {
                    c.faint
                };
                ui.out.sprites.push(Sprite { key: format!("dot:{}", t.id), r: rect(r.cx() - w / 2.0, r.bottom() - 5.0 - ease(st), w, 3.4), draw: Drawn::Dot(col), magnify: false });
            }
        });
    }
    if n < tasks.len() {
        f.add(slot_of(st, Island::Apps), |ui, r| {
            let alert = tasks[n..].iter().any(|t| st.alert(t));
            ui.p.icon(g::MORE, r, 16.0, if alert { c.warn } else { c.dim });
            ui.spot(r.center(36.0, 32.0), tr("More apps"), 11.0, Act::Toggle(What::Widget(Island::Apps)));
        });
    }
    f.gap(5.0);
}

/// What an agent is up to.
pub fn doing(p: Phase) -> &'static str {
    match p {
        Phase::Question => tr("Waiting for your answer"),
        Phase::Approval => tr("Waiting for your permission"),
        Phase::Failed => tr("Stopped by an error"),
        Phase::Done => tr("Finished"),
        Phase::Working | Phase::Idle => tr("At work"),
    }
}
pub fn greeting(st: &State) -> String {
    let hello = match minutes(st.now) / 60 {
        5..=11 => tr("Good morning"),
        12..=17 => tr("Good afternoon"),
        18..=22 => tr("Good evening"),
        _ => tr("Good night"),
    };
    let name = if st.cfg.general.name.is_empty() { st.user.split(' ').next().unwrap_or("") } else { &st.cfg.general.name };
    if name.is_empty() {
        hello.into()
    } else {
        format!("{hello}, {name}")
    }
}
/// What the pill says while nothing is going on.
fn quiet(st: &State) -> String {
    let home = &st.cfg.home;
    let ask = || st.cfg.models.chosen().map(|m| format!("{} {}", tr("Ask"), m.name));
    let next = || {
        let midnight = st.today().at(0);
        st.agenda(st.today()).into_iter().find(|e| e.0 > st.now.max(midnight)).map(|e| format!("{}  {}", st.clock(minutes(e.0)), e.2))
    };
    let due = || {
        let n = st.todos.iter().filter(|t| !t.done).count() as u64;
        (n > 0).then(|| plural(n, "thing to do", "things to do", ["rzecz do zrobienia", "rzeczy do zrobienia", "rzeczy do zrobienia"]))
    };
    let said = match home.idle {
        Idle::Useful => next().or_else(due).or_else(ask),
        Idle::Ask => ask(),
        Idle::Date => Some(smooth_core::i18n::long_date(st.today())),
        Idle::Greeting => None,
        Idle::Words => Some(home.words.trim().to_string()).filter(|w| !w.is_empty()),
    };
    said.unwrap_or_else(|| greeting(st))
}
/// The colour of the album cover, if that is wanted and there is one.
pub fn music_color(st: &State) -> Color {
    st.cover.as_ref().and_then(|c| c.2).filter(|_| st.cfg.look.album_colour).unwrap_or(st.pal.accent)
}

/// Where the picture of a screenshot sits in the pill.
pub fn shot_place(st: &State) -> Option<Rect> {
    let (r, z) = (shot_frame(st)?, zoom(st));
    Some(rect(r.x * z, r.y * z, r.w * z, r.h * z))
}
fn shot_frame(st: &State) -> Option<Rect> {
    let p = st.stash.get(st.shot?.id)?.picture?;
    let h = pill_inner(st) - SHOT_GAP * 2.0;
    let w = (h * p.w as f32 / p.h.max(1) as f32).clamp(h, 64.0).round();
    Some(rect(SHOT_GAP, SHOT_GAP, w, h))
}

fn pill(f: &mut Flow, st: &State) {
    let c = f.c;
    // Two lines, one above the other.
    let lines = |r: Rect| (rect(r.x, r.cy() - 17.0, r.w, 18.0), rect(r.x, r.cy(), r.w, 16.0));
    match st.pill() {
        Pill::Idle => {
            f.gap(18.0);
            f.add(8.0, |ui, r| ui.p.circle(r.cx(), r.cy(), 3.5, c.accent));
            f.gap(9.0);
            let said = quiet(st);
            let w = f.sh.measure(&said, 13.5, 600, None).0.ceil() + 2.0;
            f.add(w.min(260.0), |ui, r| ui.text(&said, r, 13.5, 600, c.text));
            f.gap(20.0);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let waits = a.phase.waits();
            f.gap(11.0);
            f.add(26.0, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(26.0, 26.0)),
                None => ui.p.icon(g::CODE, r, 16.0, c.dim),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            let title = match n {
                1 => a.title.clone(),
                _ if waits => plural(n, "agent waits for you", "agents wait for you", ["agent czeka na Ciebie", "agenci czekają na Ciebie", "agentów czeka na Ciebie"]),
                _ => plural(n, "agent at work", "agents at work", ["agent pracuje", "agenci pracują", "agentów pracuje"]),
            };
            let w = f.sh.measure(&title, 13.0, 600, None).0.ceil() + 2.0;
            f.add(w.clamp(60.0, 230.0), |ui, r| {
                if n > 1 {
                    return ui.text(&title, r, 13.0, 600, if waits { c.warn } else { c.text });
                }
                let (one, two) = lines(r);
                ui.text(&title, one, 13.0, 600, c.text);
                ui.text(doing(a.phase), two, 11.5, 400, if waits { c.warn } else { c.dim });
            });
            f.gap(18.0);
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                let side = 30.0f32.min(r.h - 8.0);
                let r = r.center(side, side);
                match &st.cover {
                    Some(k) => ui.p.image(&k.1, r, 9.0, 1.0),
                    None => ui.picture(&IconRef::App(t.app.clone()), r),
                }
            });
            f.gap(10.0);
            let w = f.sh.measure(&t.title, 13.0, 600, None).0.max(f.sh.measure(&t.artist, 11.5, 400, None).0).ceil() + 2.0;
            let shown = w.clamp(60.0, 210.0);
            f.add(shown, |ui, r| {
                let full = ui.p.measure(&t.title, 13.0, 600);
                let (title, artist) = if t.artist.is_empty() { (r, None) } else { (lines(r).0, Some(lines(r).1)) };
                let style = Ui::style(13.0, 600, c.text, Align::Left);
                if full > r.w && st.cfg.look.marquee && st.look.animations {
                    ui.out.marquee = Some((title, t.title.clone(), style));
                } else {
                    ui.p.text(&t.title, title, style);
                }
                if let Some(a) = artist {
                    ui.text(&t.artist, a, 11.5, 400, c.dim);
                }
            });
            f.gap(14.0);
            f.add(26.0, |ui, r| ui.out.wave = Some((r.center(26.0, 20.0), music_color(st))));
            f.gap(16.0);
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            let left = t.left().as_secs_f32();
            f.gap(10.0);
            f.add(28.0, |ui, r| {
                ui.p.ring(r.cx(), r.cy(), 12.0, 3.0, left / t.total.max(1) as f32, c.accent, c.track);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            f.sized(&countdown(left.ceil() as i64), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(
                if t.paused.is_some() {
                    tr("Paused")
                } else if t.focus {
                    tr("Focus")
                } else {
                    tr("Timer")
                },
                12.5,
                400,
                c.dim,
            );
            f.gap(10.0);
            f.add(30.0, |ui, r| {
                let r = r.center(30.0, 30.0);
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r, gl, l, Act::TimerPause);
            });
            f.gap(8.0);
        }
        Pill::Toast => {
            let Some(Toast { note: n, .. }) = &st.toast else { return };
            // It stays within the bar, whatever the height of that.
            let face = (f.h - 12.0).min(34.0);
            f.gap(9.0);
            f.add(face, |ui, r| match smooth_core::color::Color::parse(&n.body) {
                _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r.center(face, face)),
                Some(picked) => ui.p.fill(r.center(face - 4.0, face - 4.0), 8.0, picked),
                None if n.app == smooth_core::APP => super::welcome::mark(ui, r.center(face - 8.0, face - 8.0)),
                None => ui.p.icon(g::BELL, r, 20.0, c.dim),
            });
            f.gap(11.0);
            let body = n.body.replace('\n', " · ");
            let w = f.sh.measure(&n.title, 13.0, 600, None).0.max(f.sh.measure(&body, 11.5, 400, None).0).clamp(150.0, 330.0).ceil() + 2.0;
            f.add(w, |ui, r| {
                let (one, two) = lines(r);
                ui.text(if n.title.is_empty() { &n.app } else { &n.title }, one, 13.0, 600, c.text);
                ui.text(if body.is_empty() { &n.app } else { &body }, two, 11.5, 400, c.dim);
            });
            f.gap(8.0);
            f.add(30.0, |ui, r| {
                ui.icon_button(r.center(28.0, 28.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
            });
            f.gap(12.0);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_frame(st)?))) else { return };
            f.gap(SHOT_GAP);
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(11.0);
            let (title, sub) = (tr("Screenshot"), tr("Drag it anywhere"));
            let w = f.sh.measure(title, 13.0, 600, None).0.max(f.sh.measure(sub, 11.5, 400, None).0).ceil() + 2.0;
            f.add(w, |ui, r| {
                let (one, two) = lines(r);
                ui.text(title, one, 13.0, 600, c.text);
                ui.text(sub, two, 11.5, 400, c.dim);
            });
            f.gap(20.0);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.gap(18.0);
            f.icon(g::KEY, 14.0, c.dim);
            f.gap(9.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
            f.gap(18.0);
        }
        Pill::Volume => {
            let (v, sign) = match st.overall {
                Some(v) => (v, loudness(v)),
                None => (if st.sound.muted { 0.0 } else { st.sound.volume }, volume_glyph(st)),
            };
            f.gap(16.0);
            f.icon(sign, 16.0, c.text);
            f.gap(12.0);
            f.add(130.0, |ui, r| {
                let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
                ui.p.fill(b, 3.0, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
            });
            f.gap(12.0);
            f.sized(&percent(v), "100%", 13.0, 600, c.text);
            f.gap(16.0);
        }
        Pill::Next(i) => {
            let e = &st.events[i];
            let min = (e.start - st.now + 59) / 60;
            f.gap(16.0);
            f.icon(g::CALENDAR, 15.0, c.accent);
            f.gap(10.0);
            let w = f.sh.measure(&e.title, 13.0, 600, None).0.min(210.0).ceil() + 1.0;
            f.add(w, |ui, r| ui.text(&e.title, r, 13.0, 600, c.text));
            f.gap(8.0);
            f.text(&if min > 0 { format!("{} {min} min", tr("in")) } else { tr("now").to_string() }, 12.5, 400, c.dim);
            f.gap(18.0);
        }
    }
}

/// `482913` → `482 913`.
pub fn spaced(d: &str) -> String {
    let n = d.chars().count();
    if n < 5 || d.contains(['-', ' ']) {
        return d.into();
    }
    d.chars().take(n / 2).chain([' ']).chain(d.chars().skip(n / 2)).collect()
}

/// A one-time code from a notification.
pub fn code(ui: &mut Ui) {
    let Some(k) = &ui.st.code else { return };
    let c = ui.c;
    let mut a = ui.p.area().inset(22.0, 20.0);
    let mut head = a.cut_top(22.0);
    ui.icon_button(head.cut_right(24.0), g::CLOSE, tr("Close"), Act::Close);
    ui.p.icon(g::KEY, head.cut_left(18.0), 14.0, c.dim);
    head.cut_left(8.0);
    ui.text(&format!("{} {}", tr("Code from"), k.from), head, 13.0, 400, c.dim);
    a.cut_top(16.0);
    let row = a.cut_top(60.0);
    let n = k.digits.chars().count();
    let half = if n >= 5 { n / 2 } else { n };
    let (w, gap, mid) = (((row.w - 16.0) / n as f32 - 6.0).min(48.0), 6.0, 14.0);
    let total = n as f32 * w + (n as f32 - 1.0) * gap + if half < n { mid - gap } else { 0.0 };
    let mut x = row.cx() - total / 2.0;
    for (i, ch) in k.digits.chars().enumerate() {
        let r = rect(x, row.y, w, row.h);
        ui.p.fill(r, 13.0, if k.copied { c.good.alpha(0.22) } else { c.card });
        ui.center(&ch.to_string(), r, 28.0, 600, if k.copied { c.good } else { c.text });
        x += w + if i + 1 == half { mid } else { gap };
    }
    let b = a.cut_bottom(38.0);
    let (gl, l) = if k.copied { (g::CHECK, tr("Copied")) } else { (g::COPY, tr("Copy")) };
    ui.button(b, Some(gl), l, if k.copied { Kind::Normal } else { Kind::Primary }, Act::CopyCode);
}

#[cfg(test)]
mod tests {
    #[test]
    fn codes_are_split_in_half() {
        assert_eq!(super::spaced("482913"), "482 913");
        assert_eq!(super::spaced("1234"), "1234");
        assert_eq!(super::spaced("AB-12-CD"), "AB-12-CD");
    }
}
