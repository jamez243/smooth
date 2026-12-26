//! Right-click menus.
use crate::search;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::config::Island;
use smooth_core::i18n::tr;
use smooth_core::rect;
use smooth_core::removal::{self, Remove};
use smooth_core::stash::StashKind;
use std::rc::Rc;

struct Item {
    glyph: char,
    label: String,
    act: Act,
    bad: bool,
}
const ROW: f32 = 34.0;
const GAP: f32 = 9.0;
/// Marks a line that only says something.
const QUESTION: char = ' ';
/// A choice that is not made.
const UNSET: char = '\0';

/// Names what the uninstaller belongs to, which may be more than the app that was clicked.
pub fn question(st: &State, id: &str) -> String {
    let name = match st.app(id).map(|a| &a.remove) {
        Some(Remove::Entry(e)) => removal::title(&st.app_name(id), e),
        _ => st.app_name(id),
    };
    tr("Uninstall {}?").replace("{}", &name)
}
fn items(st: &State, monitor: isize, m: &Menu) -> Vec<Option<Item>> {
    let i = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: false });
    let bad = |glyph, label: &str, act| Some(Item { glyph, label: label.into(), act, bad: true });
    match m {
        Menu::App(id) if Desk::by_id(id).is_some() => {
            let (open, pinned) = st.tasks.iter().find(|t| t.id == *id).map_or((false, false), |t| (!t.windows.is_empty(), t.pinned));
            let first = if open { i(g::CLOSE, tr("Close"), Act::CloseApp(id.clone())) } else { i(g::WINDOW, tr("Open"), Act::Launch(id.clone())) };
            vec![first, if pinned { i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())) } else { i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())) }]
        }
        Menu::App(id) => {
            let t = st.tasks.iter().find(|t| t.id == *id);
            let windows = st.windows_on(id, monitor).len();
            let open = windows > 0;
            let game = id.starts_with("steam:");
            let mut v = vec![];
            if open && !game {
                v.push(i(g::ADD, tr("New window"), Act::NewWindow(id.clone())));
            } else if !open {
                v.push(i(g::WINDOW, tr("Open"), Act::Launch(id.clone())));
            }
            if !game {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend(search::place(st, id).map(|(glyph, label, act)| i(glyph, label, act)));
            if windows > 1 {
                // The way to them without a mouse to hover with.
                v.push(i(g::APPS, tr("All windows"), Act::Windows(id.clone())));
            }
            v.push(None);
            v.push(if t.is_some_and(|t| t.pinned) { i(g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.clone())) } else { i(g::PIN, tr("Pin to the bar"), Act::Pin(id.clone())) });
            v.push(i(g::FOLDER, tr("Add to a folder…"), Act::Open(What::Menu(Menu::AddTo(id.clone())))));
            v.push(if st.cfg.bar.icons.contains_key(id) { i(g::RESTART, tr("Original icon"), Act::ResetIcon(id.clone())) } else { i(g::PICTURE, tr("Change icon…"), Act::ChooseIcon(id.clone())) });
            v.push(i(g::HIDE, tr("Hide from the bar"), Act::HideApp(id.clone())));
            if open {
                v.push(None);
                v.push(i(g::CLOSE, if windows > 1 { tr("Close all windows") } else { tr("Close") }, Act::CloseApp(id.clone())));
                // Explorer is also the desktop.
                if !id.eq_ignore_ascii_case(smooth_core::tasks::EXPLORER) {
                    v.push(bad(g::STOP, tr("End task"), Act::EndTask(id.clone())));
                }
            }
            v
        }
        Menu::StartApp(id) => {
            let [run, pins, gone] = search::with_app(st, id);
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            v.extend(run.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            v.push(None);
            v.extend(pins.into_iter().map(|(glyph, label, act)| i(glyph, label, act)));
            if st.cfg.search.all_apps && st.cfg.search.useful && st.app(id).is_some() {
                let away = crate::views::start::away(st, id);
                v.push(i(if away { g::CHECK } else { g::HIDE }, if away { tr("Always list in Start") } else { tr("Do not list in Start") }, Act::StartShow(id.clone(), away)));
            }
            if !gone.is_empty() {
                v.push(None);
                v.extend(gone.into_iter().map(|(glyph, label, act)| bad(glyph, label, act)));
            }
            v
        }
        Menu::Uninstall(id) => {
            // The question comes first, right under the pointer, so a second click hits nothing.
            let first = Item { glyph: QUESTION, label: question(st, id), act: Act::None, bad: false };
            vec![Some(first), None, bad(g::DELETE, tr("Uninstall"), Act::Uninstall(id.clone())), i(g::CLOSE, tr("Cancel"), Act::None)]
        }
        Menu::AddTo(id) => {
            let mut v: Vec<_> = st
                .cfg
                .bar
                .folders
                .iter()
                .enumerate()
                .map(|(n, f)| {
                    let (on, app) = (f.apps.contains(id), id.clone());
                    i(if on { g::CHECK } else { g::FOLDER }, &f.name, Act::Set(Rc::new(move |c| c.bar.file(n, &app, !on))))
                })
                .collect();
            if !v.is_empty() {
                v.push(None);
            }
            v.push(i(g::ADD, tr("New folder"), Act::NewFolder(Some(id.clone()))));
            v
        }
        Menu::Folder(n) => {
            let n = *n;
            vec![
                i(g::ADD, tr("Add apps…"), Act::AddApps(Some(n))),
                i(g::SETTINGS, tr("Icon and what it is for…"), Act::Area(format!("folder:{n}"))),
                if st.cfg.bar.folders.get(n).is_some_and(|f| f.among.is_some()) {
                    i(g::FOLDER, tr("Put with the other folders"), Act::Set(Rc::new(move |c| c.bar.seat(n, None))))
                } else {
                    i(g::PIN, tr("Put next to the Start button"), Act::Set(Rc::new(move |c| c.bar.seat(n, Some(0)))))
                },
                None,
                i(g::FOLDER, tr("New folder"), Act::NewFolder(None)),
                bad(g::DELETE, tr("Delete the folder"), Act::DropFolder(n)),
            ]
        }
        Menu::Space(p) => {
            let p = *p;
            vec![
                i(g::ADD, tr("Add more blank space"), Act::Set(Rc::new(|c| c.bar.add_padding()))),
                i(g::CLOSE, tr("Take off the bar"), Act::Set(Rc::new(move |c| c.bar.order.retain(|x| *x != p)))),
                i(g::APPS, tr("What is on the bar"), Act::Open(What::Settings(Page::Bar))),
            ]
        }
        Menu::Filed(n, id) => {
            let (n, app) = (*n, id.clone());
            let out = Act::Set(Rc::new(move |c| c.bar.file(n, &app, false)));
            let mut v = vec![i(g::WINDOW, tr("Open"), Act::Launch(id.clone()))];
            if !id.starts_with("steam:") {
                v.push(i(g::SHIELD, tr("Run as administrator"), Act::Admin(id.clone())));
            }
            v.extend([None, i(g::CLOSE, tr("Take out of the folder"), out)]);
            v
        }
        Menu::File(path) => {
            vec![i(g::WINDOW, tr("Open"), Act::Url(path.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone())), i(g::COPY, tr("Copy the path"), Act::Copy(path.clone()))]
        }
        Menu::Bar(Some(on)) => {
            let on = *on;
            let row = |(name, yes, set): (&str, bool, Change)| i(if yes { g::CHECK } else { UNSET }, name, Act::Set(set));
            let mut v: Vec<_> = super::areas::choices(st, on).into_iter().map(row).collect();
            if on == Island::Disk {
                v.push(None);
                v.extend(super::areas::disk(st).into_iter().map(row));
            }
            if !v.is_empty() {
                v.push(None);
            }
            let name = super::settings::island_name(st, on);
            v.push(i(g::EDIT, &tr("Edit: {}").replace("{}", name), Act::Area(on.id())));
            if !on.fixed() {
                v.push(i(g::HIDE, tr("Take off the bar"), Act::Set(Rc::new(move |c| c.bar.order.retain(|x| *x != on)))));
            }
            v.push(None);
            v.extend(items(st, monitor, &Menu::Bar(None)));
            v
        }
        Menu::Bar(None) => {
            let mut v = vec![];
            if st.update.newer().is_some() {
                v = vec![i(g::DOWNLOAD, tr("Update Smooth"), Act::Open(What::Update)), None];
            }
            v.extend([
                i(g::SPEED, tr("Task Manager"), search::task_manager(st)),
                i(g::RESTART, tr("Restart Explorer"), Act::RestartExplorer),
                None,
                i(g::SETTINGS, tr("Settings"), Act::Open(What::Settings(Page::General))),
                i(g::ADD, tr("Add folder"), Act::NewFolder(None)),
                i(g::APPS, tr("What is on the bar"), Act::Open(What::Settings(Page::Bar))),
                i(g::BRUSH, tr("Areas of the bar"), Act::Open(What::Settings(Page::Areas))),
                None,
                i(g::CLOSE, tr("Quit"), Act::Quit),
            ]);
            let m = &st.cfg.modes;
            let modes: Vec<_> = m.list.iter().map(|x| i(if x.name == m.current { g::CHECK } else { g::WINDOW }, &x.name, Act::Enter(x.name.clone()))).collect();
            if !modes.is_empty() {
                v.push(None);
                v.extend(modes);
            }
            v
        }
        Menu::Start => {
            let on = &st.cfg.search.start_menu;
            let mut v: Vec<_> =
                search::TOOLS.iter().filter(|t| on.iter().any(|o| o == t.0)).map(|t| i(t.3, tr(t.1), if t.0 == "task-manager" { search::task_manager(st) } else { Act::Url(t.2.into()) })).collect();
            if !v.is_empty() {
                v.push(None);
            }
            v.extend([i(g::EDIT, tr("Change this menu"), Act::Open(What::Settings(Page::Search))), None]);
            v.extend(items(st, monitor, &Menu::Power));
            v
        }
        Menu::Power => vec![
            i(g::LOCK, tr("Lock"), Act::Session(Session::Lock)),
            i(g::MOON, tr("Sleep"), Act::Session(Session::Sleep)),
            i(g::SIGN_OUT, tr("Sign out"), Act::Session(Session::SignOut)),
            None,
            i(g::RESTART, tr("Restart"), Act::Session(Session::Restart)),
            i(g::POWER, tr("Shut down"), Act::Session(Session::ShutDown)),
        ],
        Menu::Tray(pid, key) => {
            let (glyph, label) = if st.cfg.bar.tray_pins.contains(key) { (g::UNPIN, tr("Unpin from the bar")) } else { (g::PIN, tr("Pin to the bar")) };
            let mut rows = vec![];
            if !key.is_empty() {
                let key = key.clone();
                rows.push(i(glyph, label, Act::Set(Rc::new(move |c| c.bar.toggle_tray_pin(&key)))));
            }
            if let Some(pid) = pid {
                rows.push(bad(g::STOP, tr("End task"), Act::EndProcess(*pid)));
            }
            rows
        }
        Menu::Stash(id) => {
            let Some(x) = st.stash.items.iter().find(|i| i.id == *id) else { return vec![] };
            let mut v = vec![
                i(g::PASTE, tr("Paste"), Act::Paste(*id)),
                i(g::COPY, tr("Copy"), Act::StashCopy(*id)),
                i(if x.pinned { g::UNPIN } else { g::PIN }, if x.pinned { tr("Unpin") } else { tr("Keep") }, Act::StashPin(*id)),
                None,
            ];
            match &x.kind {
                StashKind::Files(f) => {
                    if let Some(f) = f.first() {
                        v.push(i(g::WINDOW, tr("Open"), Act::Url(f.clone())));
                        v.push(i(g::FOLDER, tr("Show in folder"), Act::Reveal(f.clone())));
                    }
                }
                StashKind::Text(_) if x.link().is_some() => v.extend(x.link().map(|l| i(g::GLOBE, tr("Open link"), Act::Url(l.into())))),
                StashKind::Image(p) => {
                    v.extend([i(g::WINDOW, tr("Open"), Act::Url(p.clone())), i(g::EDIT, tr("Draw on it"), Act::Edit(p.clone())), i(g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone()))])
                }
                _ => {}
            }
            if super::clips::can_ask(st, x) {
                v.extend(super::clips::questions(x).into_iter().map(|(label, act)| i(g::ROBOT, label, act)));
            }
            if v.last().is_some_and(|l| l.is_some()) {
                v.push(None);
            }
            v.push(bad(g::DELETE, tr("Delete"), Act::StashDelete(*id)));
            v
        }
    }
}

pub fn size(st: &State, sh: &Shared, ctx: Ctx, m: &Menu) -> (f32, f32) {
    let v = items(st, ctx.monitor, m);
    let w = v.iter().flatten().map(|i| sh.measure(&i.label, 13.0, if i.glyph == QUESTION { 600 } else { 400 }, None).0 - if i.glyph == QUESTION { 28.0 } else { 0.0 });
    let w = w.fold(120.0, f32::max).min(320.0);
    (w.ceil() + 68.0, v.iter().map(|i| if i.is_some() { ROW } else { GAP }).sum::<f32>() + 14.0)
}

pub fn draw(ui: &mut Ui, m: &Menu) {
    let c = ui.c;
    let mut a = ui.p.area().inset(7.0, 7.0);
    for i in items(ui.st, ui.ctx.monitor, m) {
        let Some(i) = i else {
            let r = a.cut_top(GAP);
            ui.p.fill(rect(r.x + 8.0, r.cy() - 0.5, r.w - 16.0, 1.0), 0.0, c.line);
            continue;
        };
        let r = a.cut_top(ROW);
        if i.glyph == QUESTION {
            ui.text(&i.label, r.inset(11.0, 0.0), 13.0, 600, c.text);
            continue;
        }
        ui.spot(r, &i.label, 11.0, i.act);
        let mut q = r.inset(11.0, 0.0);
        let col = if i.bad { c.bad } else { c.text };
        let sign = q.cut_left(16.0);
        if i.glyph != UNSET {
            ui.p.icon(i.glyph, sign, 14.0, if i.bad { c.bad } else { c.dim });
        }
        q.cut_left(12.0);
        ui.text(&i.label, q, 13.0, 400, col);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_chat_can_stay_on_the_bar() {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, polish: false, accent: None };
        let mut st = State::new(Default::default(), look);
        let acts = |st: &State| items(st, 1, &Menu::App(CHAT.into())).into_iter().flatten().map(|i| i.act).collect::<Vec<_>>();
        let task = |windows, pinned| smooth_core::tasks::Task { id: CHAT.into(), windows, pinned };
        st.tasks = vec![task(vec![7], false)];
        assert!(matches!(acts(&st)[..], [Act::CloseApp(_), Act::Pin(_)]));
        // Its window is gone, its button is not.
        st.tasks = vec![task(vec![], true)];
        assert!(matches!(acts(&st)[..], [Act::Launch(_), Act::Unpin(_)]));
    }
}
