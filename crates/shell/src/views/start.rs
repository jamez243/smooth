//! Start and search are one panel: typing turns the first into the second.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::apps::App;
use std::collections::BTreeMap;

const PAD: f32 = 18.0;
const COLS: usize = 6;
const TILE: f32 = 92.0;
pub const ROWS: usize = 7;
const ROW: f32 = 50.0;
/// The card next to the results: its picture, names and button, and a line for everything else that can be done.
const CARD: f32 = 198.0;
const LINE: f32 = 34.0;

/// What is pinned in Start: the user's choice, or else the taskbar's pins.
pub fn pinned(st: &State) -> Vec<String> {
    match &st.cfg.bar.start_pins {
        Some(p) => p.clone(),
        None => st.pins().to_vec(),
    }
}
/// How long an app may lie around before it counts as not used, in days.
const UNUSED: i64 = 30;

/// Whether an app is put away. `used`: the days on record, and the seconds of each app.
fn hides(st: &State, a: &App, used: &(usize, BTreeMap<String, i64>)) -> bool {
    let cfg = &st.cfg.search;
    if !cfg.useful || cfg.shown.contains(&a.id) {
        return false;
    }
    if cfg.hidden.contains(&a.id) {
        return true;
    }
    let secs = |k: &str| if k.is_empty() { 0 } else { used.1.get(&k.to_lowercase()).copied().unwrap_or(0) };
    if secs(&a.id) + secs(&a.target) > 0 || st.pins().contains(&a.id) || pinned(st).contains(&a.id) {
        return false;
    }
    // Before two weeks have gone by, nobody knows what is used. Of apps from the Store the age is unknown.
    let old = a.since > 0 && a.since < smooth_platform::util::now() - UNUSED * 86400;
    a.rare || old && used.0 >= 14
}
fn used(st: &State) -> (usize, BTreeMap<String, i64>) {
    st.screen.since(st.today().add(-UNUSED))
}
pub fn away(st: &State, id: &str) -> bool {
    st.app(id).is_some_and(|a| hides(st, a, &used(st)))
}

enum Row<'a> {
    Letter(char),
    App(&'a App, bool),
    /// Its name, how many apps are in it, and whether it is open.
    Folder(&'a str, usize, bool),
    Tiles(Vec<&'a App>),
    More(usize, bool),
}
impl Row<'_> {
    fn height(&self) -> f32 {
        match self {
            Row::Letter(_) => 30.0,
            Row::App(..) | Row::Folder(..) => 42.0,
            Row::Tiles(_) => TILE,
            Row::More(..) => 48.0,
        }
    }
}
const MORE: &str = "\n";
fn letter(name: &str) -> char {
    let c = name.chars().next().and_then(|c| smooth_core::search::fold(c).to_uppercase().next()).unwrap_or('#');
    if c.is_alphabetic() {
        c
    } else {
        '#'
    }
}
/// Everything below "All apps", from top to bottom.
fn rows(st: &State) -> Vec<Row<'_>> {
    let mut out = vec![];
    if !st.cfg.search.all_apps {
        return out;
    }
    let used = used(st);
    let (rest, shown): (Vec<&App>, Vec<&App>) = st.apps.iter().partition(|a| hides(st, a, &used));
    lay(st, shown, &mut out);
    if !rest.is_empty() {
        let open = st.start_open.contains(MORE);
        out.push(Row::More(rest.len(), open));
        if open {
            // Without their folders: it is a list to look something up in.
            match st.cfg.search.list {
                true => out.extend(rest.into_iter().map(|a| Row::App(a, false))),
                false => out.extend(rest.chunks(COLS).map(|r| Row::Tiles(r.to_vec()))),
            }
        }
    }
    out
}
fn lay<'a>(st: &State, apps: Vec<&'a App>, out: &mut Vec<Row<'a>>) {
    if !st.cfg.search.list {
        return out.extend(apps.chunks(COLS).map(|r| Row::Tiles(r.to_vec())));
    }
    let mut folders: BTreeMap<&str, Vec<&App>> = BTreeMap::new();
    for a in apps.iter().filter(|a| !a.folder.is_empty()) {
        folders.entry(&a.folder).or_default().push(a);
    }
    // One thing alone needs no folder.
    folders.retain(|_, v| v.len() > 1);
    let mut all: Vec<(&str, Option<&App>)> = folders.keys().map(|f| (*f, None)).collect();
    all.extend(apps.iter().filter(|a| !folders.contains_key(a.folder.as_str())).map(|a| (a.name.as_str(), Some(*a))));
    let sign = |n: &str| (letter(n) != '#', n.chars().flat_map(|c| smooth_core::search::fold(c).to_lowercase()).collect::<String>());
    all.sort_by_cached_key(|x| sign(x.0));
    let mut last = None;
    for (name, app) in all {
        let l = letter(name);
        if last.replace(l) != Some(l) {
            out.push(Row::Letter(l));
        }
        let Some(a) = app else {
            let open = st.start_open.contains(name);
            out.push(Row::Folder(name, folders[name].len(), open));
            if open {
                out.extend(folders[name].iter().map(|a| Row::App(a, true)));
            }
            continue;
        };
        out.push(Row::App(a, false));
    }
}
fn searching(st: &State) -> bool {
    !st.draft(Field::Search).trim().is_empty()
}

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    if searching(st) {
        let list = (st.results.len().min(ROWS) as f32 * ROW).max(CARD + 3.0 * LINE);
        // Enough for any of them, so that it stays as it is while going through the list.
        let list = st.results.iter().take(ROWS).map(|h| CARD + h.more.len() as f32 * LINE).fold(list, f32::max);
        return (800.0f32.min(ctx.w - 24.0), PAD + 48.0 + 12.0 + list + 12.0 + 20.0 + PAD);
    }
    let pins = pinned(st).len().div_ceil(COLS).clamp(1, 3) as f32;
    let recent = if st.cfg.search.recent { st.recent.len().min(6).div_ceil(2) as f32 } else { 0.0 };
    // Pins, recent files and the beginning of all apps, so that it is clear there is more below.
    let apps = if !st.cfg.search.all_apps || st.apps.is_empty() { 0.0 } else { 34.0 + if st.cfg.search.list { 4.0 } else { 2.4 } * TILE };
    let list = 30.0 + pins * TILE + if recent > 0.0 { 34.0 + recent * 48.0 } else { 0.0 } + apps;
    (640.0, (PAD + 48.0 + 12.0 + list + 10.0 + 40.0 + PAD).min(ctx.h - 24.0))
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let top = a.cut_top(48.0);
    ui.field(top, Field::Search, tr("Search apps, files and the web"), Some(g::SEARCH), 15.0);
    a.cut_top(12.0);
    if searching(st) {
        return results(ui, a);
    }
    let mut foot = a.cut_bottom(40.0);
    a.cut_bottom(10.0);
    let rows: f32 = rows(st).iter().map(Row::height).sum();
    let list =
        30.0 + pinned(st).len().div_ceil(COLS).max(1) as f32 * TILE + if recent(st) > 0 { 34.0 + recent(st).div_ceil(2) as f32 * 48.0 } else { 0.0 } + if rows > 0.0 { 34.0 + rows } else { 0.0 };
    ui.out.body = Some((a, list));

    let me = foot.cut_left(260.0);
    let pic = rect(me.x, me.cy() - 15.0, 30.0, 30.0);
    ui.p.fill(pic, 15.0, c.accent);
    let name = if st.user.is_empty() { &st.cfg.general.name } else { &st.user };
    let initial: String = name.chars().next().unwrap_or('S').to_uppercase().collect();
    ui.center(&initial, pic, 13.5, 600, c.on_accent);
    ui.text(name, rect(pic.right() + 10.0, me.y, me.w - 40.0, me.h), 13.0, 600, c.text);
    ui.spot(me.inset(-4.0, 1.0), tr("Account settings"), 16.0, Act::Url("ms-settings:yourinfo".into()));
    for (gl, l, act) in [
        // Behind a menu, so that no single click turns the computer off.
        (g::POWER, tr("Power"), Act::Open(What::Menu(Menu::Power))),
        (g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
        (g::SETTINGS, tr("Windows settings"), Act::Url("ms-settings:".into())),
    ] {
        let b = foot.cut_right(40.0);
        ui.icon_button(b.center(36.0, 36.0), gl, l, act).tip = Some(l.into());
    }
}
fn recent(st: &State) -> usize {
    if st.cfg.search.recent {
        st.recent.len().min(6)
    } else {
        0
    }
}

fn tile(ui: &mut Ui, r: Rect, id: &str) {
    let name = ui.st.app_name(id);
    let q = r.inset(4.0, 3.0);
    ui.spot(q, &name, 16.0, Act::Launch(id.into())).alt = Act::Open(What::Menu(Menu::StartApp(id.into())));
    let key = ui.st.cfg.bar.icons.get(id).map_or(id, |s| s.as_str());
    ui.picture(&IconRef::App(key.into()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
    ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    ui.text(tr("Pinned"), a.cut_top(30.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    let pins = pinned(st);
    if pins.is_empty() {
        ui.text(tr("Right-click an app to pin it here"), a.cut_top(TILE).inset(6.0, 0.0), 13.0, 400, c.faint);
    }
    for row in pins.chunks(COLS) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            tile(ui, r, id);
        }
    }
    if recent(st) > 0 {
        ui.text(tr("Recent"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
        for row in st.recent[..recent(st)].chunks(2) {
            for ((name, path), mut r) in row.iter().zip(a.cut_top(48.0).columns(2, 6.0)) {
                r = r.inset(2.0, 2.0);
                ui.spot(r, name, 12.0, Act::Url(path.clone())).alt = Act::Open(What::Menu(Menu::File(path.clone())));
                r.cut_left(8.0);
                ui.picture(&IconRef::File(path.clone()), r.cut_left(28.0).center(26.0, 26.0));
                r.cut_left(10.0);
                ui.text(name, r, 12.5, 400, c.text);
            }
        }
    }
    // The list takes a moment after the start.
    let rows = rows(st);
    if !rows.is_empty() {
        ui.text(tr("All apps"), a.cut_top(34.0).inset(6.0, 0.0), 13.0, 600, c.dim);
    }
    for row in &rows {
        let mut r = a.cut_top(row.height());
        match row {
            Row::Letter(l) => {
                ui.text(&l.to_string(), r.inset(12.0, 0.0), 12.0, 600, c.faint);
            }
            Row::App(app, inside) => {
                if *inside {
                    let edge = r.cut_left(30.0);
                    ui.p.fill(rect(edge.x + 20.0, edge.y, 2.0, edge.h), 0.0, c.track);
                }
                line(ui, r, app);
            }
            Row::Folder(name, n, open) => {
                let q = r.inset(2.0, 1.0);
                ui.spot(q, name, 12.0, Act::StartFold(name.to_string()));
                let mut q = q.inset(10.0, 0.0);
                ui.p.icon(g::FOLDER, q.cut_left(28.0), 17.0, c.accent);
                q.cut_left(12.0);
                ui.p.icon(if *open { g::UP } else { g::DOWN }, q.cut_right(24.0), 10.0, c.dim);
                ui.right(&n.to_string(), q.cut_right(40.0), 12.0, 400, c.faint);
                ui.text(name, q, 13.0, 400, c.text);
            }
            Row::Tiles(apps) => {
                for (app, r) in apps.iter().zip(r.columns(COLS, 0.0)) {
                    tile(ui, r, &app.id);
                }
            }
            Row::More(n, open) => {
                let q = r.inset(2.0, 5.0);
                let title = format!("{} ({n})", tr("Tools and rarely used"));
                ui.spot(q, &title, 12.0, Act::StartFold(MORE.into()));
                let mut q = q.inset(10.0, 0.0);
                ui.p.icon(if *open { g::UP } else { g::DOWN }, q.cut_left(28.0), 11.0, c.dim);
                q.cut_left(12.0);
                ui.text(&title, q, 13.0, 600, c.dim);
            }
        }
    }
}
fn line(ui: &mut Ui, r: Rect, app: &App) {
    let name = ui.st.app_name(&app.id);
    let q = r.inset(2.0, 1.0);
    ui.spot(q, &name, 12.0, Act::Launch(app.id.clone())).alt = Act::Open(What::Menu(Menu::StartApp(app.id.clone())));
    let key = ui.st.cfg.bar.icons.get(&app.id).map_or(app.id.as_str(), |s| s.as_str());
    let mut q = q.inset(10.0, 0.0);
    ui.picture(&IconRef::App(key.into()), q.cut_left(28.0).center(26.0, 26.0));
    q.cut_left(12.0);
    ui.text(&name, q, 13.0, 400, ui.c.text);
}

fn results(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut foot = a.cut_bottom(20.0);
    for (key, what) in [("Enter", tr("Open")), ("Ctrl + Enter", tr("As administrator")), ("↑ ↓", tr("Choose")), ("Esc", tr("Close"))] {
        let w = ui.p.measure(key, 11.0, 600) + 12.0;
        let k = foot.cut_left(w);
        ui.p.fill(k, 6.0, c.track);
        ui.center(key, k, 11.0, 600, c.dim);
        foot.cut_left(7.0);
        let w = ui.p.measure(what, 11.5, 400) + 18.0;
        ui.text(what, foot.cut_left(w), 11.5, 400, c.faint);
    }
    a.cut_bottom(12.0);
    let mut side = a.cut_right(a.w * 0.4);
    a.cut_right(14.0);
    if st.results.is_empty() {
        ui.empty(a, g::SEARCH, tr("Nothing found"), st.draft(Field::Search));
        return;
    }
    for (i, h) in st.results.iter().take(ROWS).enumerate() {
        let r = a.cut_top(ROW);
        let q = r.inset(0.0, 1.5);
        if i == st.selected {
            ui.out.ring = Some((q, 13.0));
        }
        let s = ui.spot(q, &format!("{}. {}", h.title, h.kind), 13.0, Act::Result(i));
        s.role = Role::Radio(i == st.selected);
        s.alt = match (&h.act, &h.icon) {
            (Act::Launch(id), _) => Act::Open(What::Menu(Menu::StartApp(id.clone()))),
            (_, IconRef::File(p)) => Act::Open(What::Menu(Menu::File(p.clone()))),
            _ => Act::None,
        };
        let mut r = q.inset(10.0, 0.0);
        ui.picture(&h.icon, r.cut_left(30.0).center(28.0, 28.0));
        r.cut_left(12.0);
        let w = ui.p.measure(h.kind, 11.5, 400) + 4.0;
        ui.right(h.kind, r.cut_right(w), 11.5, 400, c.faint);
        r.cut_right(8.0);
        if h.sub.is_empty() {
            ui.text(&h.title, r, 13.5, 600, c.text);
        } else {
            ui.text(&h.title, rect(r.x, r.y + 5.0, r.w, 20.0), 13.5, 600, c.text);
            ui.text(&h.sub, rect(r.x, r.y + 24.0, r.w, 17.0), 11.5, 400, c.dim);
        }
    }
    let Some(h) = st.results.get(st.selected) else { return };
    ui.card(side);
    side = side.inset(14.0, 16.0);
    let file = matches!(h.icon, IconRef::File(_));
    let pic = side.cut_top(if file { 76.0 } else { 62.0 });
    match &h.icon {
        IconRef::File(p) => ui.picture(&IconRef::File(format!("preview:{p}")), pic.center(110.0, 72.0)),
        i => ui.picture(i, pic.center(58.0, 58.0)),
    }
    side.cut_top(10.0);
    ui.center(&h.title, side.cut_top(24.0), 16.0, 600, c.text);
    ui.center(if h.sub.is_empty() { h.kind } else { &h.sub }, side.cut_top(20.0), 12.0, 400, c.dim);
    side.cut_top(12.0);
    ui.button(side.cut_top(36.0), None, tr("Open"), Kind::Primary, Act::Result(st.selected));
    for (gl, l, act) in &h.more {
        if side.h < LINE {
            break;
        }
        side.cut_top(2.0);
        let mut r = side.cut_top(32.0);
        let bad = *gl == g::DELETE;
        ui.spot(r, l, 10.0, act.clone());
        r.cut_left(10.0);
        ui.p.icon(*gl, r.cut_left(18.0), 14.0, if bad { c.bad } else { c.dim });
        r.cut_left(10.0);
        ui.text(l, r, 13.0, 400, if bad { c.bad } else { c.text });
    }
}
