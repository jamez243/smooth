//! Folders of apps, and the icons programs keep in the notification area, each in a panel above the bar.
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::tasks::beyond;
use smooth_core::{rect, Rect};
use std::rc::Rc;

const PAD: f32 = 16.0;
const COLS: usize = 4;
const TILE: f32 = 92.0;
const ROW: f32 = 44.0;

// Folders.

fn rows(st: &State, n: usize) -> usize {
    st.cfg.bar.folders.get(n).map_or(0, |f| f.apps.len()).div_ceil(COLS).max(1)
}
pub fn folder_size(st: &State, ctx: Ctx, n: usize) -> (f32, f32) {
    let h = if st.adding { 420.0 } else { PAD * 2.0 + 46.0 + rows(st, n) as f32 * TILE };
    (COLS as f32 * TILE + PAD * 2.0, h.min(ctx.h - 90.0))
}
pub fn folder(ui: &mut Ui, n: usize) {
    let Some(f) = ui.st.cfg.bar.folders.get(n) else { return };
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(36.0);
    a.cut_top(10.0);
    if ui.st.adding {
        ui.icon_button(head.cut_left(34.0).center(32.0, 32.0), g::BACK, tr("Back"), Act::AddApps(None));
        head.cut_left(8.0);
        ui.field(head, Field::AddApps, tr("Search for an app to add"), Some(g::SEARCH), 14.0);
        match to_add(ui.st).len() {
            0 => ui.empty(a, g::APPS, tr("No app by that name"), ""),
            many => ui.out.body = Some((a, many as f32 * ROW)),
        }
        return;
    }
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::MORE, tr("Menu"), Act::Open(What::Menu(Menu::Folder(n))));
    ui.icon_button(head.cut_right(36.0).center(32.0, 32.0), g::ADD, tr("Add apps…"), Act::AddApps(Some(n)));
    head.cut_right(8.0);
    let tile = head.cut_left(36.0).center(32.0, 32.0);
    super::areas::draw_folder(ui, f, tile);
    head.cut_left(8.0);
    ui.field(head, Field::Folder, tr("Name of the folder"), None, 14.0);
    if f.apps.is_empty() {
        ui.empty(a, g::APPS, tr("This folder is empty"), tr("Press + to add apps"));
    } else {
        ui.out.body = Some((a, rows(ui.st, n) as f32 * TILE));
    }
}
/// Apps whose name has every word that was typed.
fn to_add(st: &State) -> Vec<&smooth_platform::apps::App> {
    let typed = st.draft(Field::AddApps).to_lowercase();
    let words: Vec<&str> = typed.split_whitespace().collect();
    st.apps.iter().filter(|a| words.is_empty() || words.iter().all(|w| a.name.to_lowercase().contains(w))).collect()
}
pub fn folder_body(ui: &mut Ui, n: usize) {
    let st = ui.st;
    let Some(f) = st.cfg.bar.folders.get(n) else { return };
    let mut a = ui.p.area();
    if st.adding {
        for app in to_add(st) {
            let r = a.cut_top(ROW);
            // Pictures out of sight are not asked for yet.
            let (on, id) = (f.apps.contains(&app.id), app.id.clone());
            let act = Act::Set(Rc::new(move |c| c.bar.file(n, &id, !on)));
            ui.spot(r.inset(0.0, 1.0), &app.name, 12.0, act).role = Role::Toggle(on);
            if !ui.p.sees(r) {
                continue;
            }
            let mut q = r.inset(10.0, 0.0);
            let key = st.cfg.bar.icons.get(&app.id).unwrap_or(&app.id);
            ui.picture(&IconRef::App(key.clone()), q.cut_left(26.0).center(26.0, 26.0));
            q.cut_left(12.0);
            let b = q.cut_right(24.0).center(22.0, 22.0);
            ui.p.fill(b, 7.0, if on { ui.c.accent } else { ui.c.track });
            ui.p.icon(if on { g::CHECK } else { g::ADD }, b, 11.0, if on { ui.c.on_accent } else { ui.c.text });
            q.cut_right(8.0);
            ui.text(&app.name, q, 13.5, if on { 600 } else { 400 }, ui.c.text);
        }
        return;
    }
    for row in f.apps.chunks(COLS) {
        for (id, r) in row.iter().zip(a.cut_top(TILE).columns(COLS, 0.0)) {
            let (name, q) = (st.app_name(id), r.inset(4.0, 3.0));
            ui.spot(q, &name, 16.0, Act::Launch(id.clone())).alt = Act::Open(What::Menu(Menu::Filed(n, id.clone())));
            let key = st.cfg.bar.icons.get(id).unwrap_or(id);
            ui.picture(&IconRef::App(key.clone()), rect(q.cx() - 20.0, q.y + 12.0, 40.0, 40.0));
            ui.center(&name, rect(q.x + 5.0, q.bottom() - 28.0, q.w - 10.0, 20.0), 12.0, 400, ui.c.text);
        }
    }
}

// Icons of the notification area.

fn exe(st: &State, i: usize) -> &str {
    st.tray_exe.get(i).map_or("", |e| e.as_str())
}
pub fn pinned(st: &State, i: usize) -> bool {
    st.cfg.bar.tray_pins.iter().any(|p| p == exe(st, i))
}
/// The icons on the bar, in the order of the user.
pub fn on_bar(st: &State) -> Vec<usize> {
    let all = super::quick::tray(st);
    st.cfg.bar.tray_pins.iter().flat_map(|p| all.iter().copied().filter(move |i| exe(st, *i) == p)).collect()
}
/// Put the program of one icon where that of another is.
pub fn reorder(st: &State, from: usize, to: usize) -> Option<Vec<String>> {
    let mut pins = st.cfg.bar.tray_pins.clone();
    let place = |i: usize| pins.iter().position(|p| p == exe(st, i));
    let (a, b) = (place(from)?, place(to)?);
    smooth_core::layout::move_item(&mut pins, a, b);
    (a != b).then_some(pins)
}
/// The name of the program, and what its icon has to say.
fn tray_name(st: &State, i: usize) -> (String, String) {
    let tip = &st.tray[i].tip;
    match st.tray_path.get(i).map_or(String::new(), |p| st.program(p)) {
        n if !n.is_empty() => (n.clone(), beyond(&n, tip)),
        _ if !tip.trim().is_empty() => (beyond("", tip), String::new()),
        _ => (tr("App in the background").into(), String::new()),
    }
}
/// The icon itself: it answers to clicks the way it would on the Windows taskbar.
pub fn tray_spot<'u>(ui: &'u mut Ui, i: usize, r: Rect) -> &'u mut Spot {
    let (name, more) = tray_name(ui.st, i);
    let name = if more.is_empty() { name } else { format!("{name}: {more}") };
    let s = ui.spot(r, &name, 11.0, Act::Tray(i));
    s.alt = Act::TrayMenu(i);
    s.tip = Some(name);
    s
}
pub fn tray_size(st: &State, ctx: Ctx) -> (f32, f32) {
    let n = super::quick::tray(st).len();
    (320.0, (PAD * 2.0 + 30.0 + if n == 0 { 100.0 } else { n as f32 * ROW }).min(ctx.h - 90.0))
}
pub fn tray(ui: &mut Ui) {
    let mut a = ui.p.area().inset(PAD, PAD);
    ui.text(tr("In the background"), a.cut_top(24.0).inset(4.0, 0.0), 15.0, 600, ui.c.text);
    a.cut_top(6.0);
    let n = super::quick::tray(ui.st).len();
    if n == 0 {
        ui.empty(a, g::APPS, tr("No icons"), tr("They come once Smooth replaces the taskbar"));
    } else {
        ui.out.body = Some((a, n as f32 * ROW));
    }
}
pub fn tray_body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for i in super::quick::tray(st) {
        let mut r = a.cut_top(ROW).inset(0.0, 1.0);
        let (name, more) = tray_name(st, i);
        let s = ui.spot(r, &name, 12.0, Act::Tray(i));
        (s.alt, s.detail) = (Act::TrayMenu(i), more.clone());
        r.cut_left(8.0);
        ui.picture(&IconRef::File(format!("tray:{i}")), r.cut_left(20.0).center(18.0, 18.0));
        r.cut_left(10.0);
        let pin = r.cut_right(38.0);
        let e = exe(st, i).to_string();
        if !e.is_empty() {
            let on = pinned(st, i);
            let act = Act::Set(Rc::new(move |c| c.bar.toggle_tray_pin(&e)));
            let b = pin.center(32.0, 32.0);
            ui.p.icon(if on { g::UNPIN } else { g::PIN }, b, 14.0, if on { c.accent } else { c.dim });
            let s = ui.spot(b, if on { tr("Unpin from the bar") } else { tr("Pin to the bar") }, 16.0, act);
            s.detail = name.clone();
            s.role = Role::Toggle(on);
        }
        let w = ui.p.measure(&name, 13.0, 400).ceil() + 2.0;
        ui.text(&name, r.cut_left(w.min(r.w)), 13.0, 400, c.text);
        r.cut_left(8.0);
        if r.w > 30.0 {
            ui.text(&more, r, 11.5, 400, c.faint);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn icons_are_pinned_by_program() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None };
        let mut st = State::new(Default::default(), look);
        st.tray_exe = vec!["steam.exe".into(), String::new()];
        assert!(!pinned(&st, 0));
        st.cfg.bar.toggle_tray_pin("steam.exe");
        assert!(pinned(&st, 0) && !pinned(&st, 1) && !pinned(&st, 7));
    }
    #[test]
    fn icons_go_by_the_name_of_their_program() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None };
        let mut st = State::new(Default::default(), look);
        st.tray_path = vec![r"C:\r\razerappengine.exe".into(), String::new()];
        st.names.insert(st.tray_path[0].clone(), "Razer Cortex".into());
        assert_eq!(st.program(&st.tray_path[0]), "Razer Cortex");
        assert_eq!(st.program(""), "");
    }
    #[test]
    fn icons_change_places_by_program() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None };
        let mut st = State::new(Default::default(), look);
        st.tray_exe = ["a.exe", "b.exe", "c.exe", "a.exe"].map(String::from).to_vec();
        // One that is not running now keeps its place.
        st.cfg.bar.tray_pins = ["a.exe", "gone.exe", "b.exe", "c.exe"].map(String::from).to_vec();
        assert_eq!(reorder(&st, 2, 0).unwrap(), ["c.exe", "a.exe", "gone.exe", "b.exe"]);
        assert_eq!((reorder(&st, 0, 3), reorder(&st, 0, 9)), (None, None));
    }
}
