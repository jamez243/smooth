//! Settings of the parts of the bar: where each one stands, what it looks like, what is in the folders.
use super::bar::folder_tile;
use super::settings::{island_name, swatches, List};
use crate::state::*;
use crate::ui::*;
use smooth_core::config::*;
use smooth_core::glyphs;
use smooth_core::i18n::{plural, tr};
use smooth_core::layout::Side;
use smooth_core::rect;
use std::rc::Rc;

fn set(f: impl Fn(&mut Config) + 'static) -> Act {
    Act::Set(Rc::new(f))
}
fn part_name(s: Side) -> &'static str {
    match s {
        Side::Left => tr("Left"),
        Side::Center => tr("Center"),
        Side::Right => tr("Right"),
    }
}

/// The parts of the bar as lists, in which islands are dragged up and down.
pub fn arrange(l: &mut List) {
    let st = l.ui.st;
    let bar = &st.cfg.bar;
    l.section(tr("Arrange"));
    l.note(tr("Hold the dots and drag to move something, also from one part into another. On the bar itself, drag an island."));
    for side in Side::ALL {
        let r = l.a.cut_top(30.0);
        if !l.dry {
            l.ui.out.marks.push((Mark::Part(side), r));
            l.ui.text(part_name(side), r.inset(4.0, 0.0), 12.5, 600, l.ui.c.accent);
        }
        let part = bar.part(side);
        if part.is_empty() {
            if let Some(r) = l.block(34.0) {
                l.ui.p.fill(r.inset(0.0, 3.0), 12.0, l.ui.c.well);
                l.ui.center(tr("Nothing here; drag something in"), r, 12.0, 400, l.ui.c.faint);
            }
        }
        for i in part {
            let Some(r) = l.block(42.0) else { continue };
            let c = l.ui.c;
            let r = r.inset(0.0, 2.0);
            let held = st.dragged == Some(i);
            l.ui.out.marks.push((Mark::Island(i), r));
            l.ui.p.fill(r, 12.0, if held { c.raised } else { c.card });
            if held {
                l.ui.p.stroke(r, 12.0, 1.6, c.accent);
            }
            let name = island_name(l.ui.st, i);
            let mut q = r.inset(10.0, 0.0);
            let s = l.ui.spot(rect(r.x, r.y, r.w - 84.0, r.h), name, 12.0, Act::None);
            s.detail = part_name(side).into();
            s.drag = Some(i.id());
            let grip = q.cut_left(20.0);
            for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)] {
                l.ui.p.circle(grip.x + 6.0 + x as f32 * 6.0, grip.cy() - 6.0 + y as f32 * 6.0, 1.5, if held { c.accent } else { c.dim });
            }
            q.cut_left(8.0);
            if !i.fixed() {
                let label = format!("{}: {name}", tr("Take off the bar"));
                l.ui.icon_button(q.cut_right(32.0).center(30.0, 30.0), g::CLOSE, &label, set(move |c| c.bar.order.retain(|x| *x != i)));
            } else {
                q.cut_right(32.0);
            }
            if !matches!(i, Island::Padding(_)) {
                let label = format!("{}: {name}", tr("Settings"));
                l.ui.icon_button(q.cut_right(36.0).center(30.0, 30.0), g::SETTINGS, &label, Act::Area(i.id()));
            }
            l.ui.text(name, q, 13.5, 400, c.text);
        }
    }
    l.section(tr("Add to the bar"));
    l.button(tr("A pill of your own"), tr("Anything from an address or a script"), tr("Make one"), Act::Open(What::Settings(Page::Own)));
    l.button(tr("Padding"), tr("Blank space; add as much as you like"), tr("Add"), set(|c| c.bar.add_padding()));
    for i in Island::ALL.iter().copied().chain(st.cfg.own.iter().map(|o| Island::Own(o.id))).filter(|i| !bar.order.contains(i)) {
        l.button(island_name(l.ui.st, i), "", tr("Add"), set(move |c| c.bar.show(i)));
    }
}

/// What a category can be told, one after another.
pub fn areas(l: &mut List) {
    l.note(tr("Open a category to change it. What you change shows on the bar at once."));
    area(l, Island::Folders, tr("Apps you keep together under one button"));
    area(l, Island::Apps, tr("The Start button, pinned and open apps"));
    pills(l);
    area(l, Island::Pill, tr("Music, notifications, timers and what comes next"));
    area(l, Island::Tray, tr("Icons of programs in the background"));
    area(l, Island::Status, tr("Weather, network, sound, date and time"));
    area(l, Island::Weather, tr("By itself, for example in the far left corner"));
}

/// The head of a part that opens. Whether it is open.
fn fold(l: &mut List, key: &str, title: &str, sub: &str) -> bool {
    let open = l.ui.st.unfolded.contains(key);
    if l.dry {
        l.ui.out.heads.push((key.into(), l.a.y, open));
    }
    if let Some(r) = l.card(title, sub, 20.0) {
        let c = l.ui.c;
        l.ui.p.icon(if open { g::UP } else { g::DOWN }, rect(r.right() - 36.0, r.y, 20.0, r.h), 11.0, if open { c.accent } else { c.dim });
        l.ui.spot(r, title, 14.0, Act::Fold(key.into())).role = Role::Toggle(open);
    }
    open
}
/// What belongs to an open part stands further in than its head, beside a line that ends with it.
fn within(l: &mut List, inside: impl FnOnce(&mut List)) {
    const STEP: f32 = 20.0;
    let (x, w, top) = (l.a.x, l.a.w, l.a.y);
    l.a.cut_left(STEP);
    inside(l);
    if !l.dry {
        let col = l.ui.c.accent.alpha(0.45);
        l.ui.p.fill(rect(x + 9.0, top + 5.0, 2.0, l.a.y - top - 10.0), 1.0, col);
    }
    (l.a.x, l.a.w) = (x, w);
    l.a.cut_top(10.0);
}
fn area(l: &mut List, i: Island, sub: &str) {
    if fold(l, &i.id(), island_name(l.ui.st, i), sub) {
        within(l, |l| inside_area(l, i));
    }
}
fn inside_area(l: &mut List, i: Island) {
    shown(l, i);
    side(l, i);
    look(l, &i.id(), &l.ui.st.cfg.bar.skin(i));
    let cfg = &l.ui.st.cfg;
    match i {
        Island::Apps => {
            icon(l, tr("Icon of the Start button"), tr("The mark of Smooth"), "apps");
            if let Some(q) = l.row(tr("App icon size"), &format!("{} px", cfg.bar.icon_size), 230.0) {
                let (least, most) = (Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX);
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.bar.icon_size - least) / (most - least), None, tr("App icon size"), Slide::IconSize);
            }
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            l.toggle(tr("Show names while pointing"), "", cfg.bar.labels, |c| c.bar.labels ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&l.ui.st.app_name(id), tr("Hidden from the bar"), tr("Show again"), set(move |c| c.bar.hidden_apps.retain(|x| *x != k)));
            }
        }
        Island::Tray => {
            icon(l, tr("Icon of the arrow"), tr("An arrow"), "tray");
            l.note(tr("Click the arrow on the bar and use the pin next to a program to keep its icon in view."));
        }
        Island::Folders => folders(l),
        Island::Weather if cfg.weather.town.is_none() => l.button(tr("Your town"), tr("Without one there is no weather to show"), tr("Choose"), Act::Open(What::Settings(Page::Feeds))),
        Island::Weather => l.note(tr("Off, the weather stands next to the clock.")),
        _ => {}
    }
}
fn shown(l: &mut List, i: Island) {
    let on = l.ui.st.cfg.bar.order.contains(&i);
    if !i.fixed() {
        l.switch(tr("Show on the bar"), "", on, set(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.show(i) }));
    }
}
fn side(l: &mut List, i: Island) {
    let now = l.ui.st.cfg.bar.side(i);
    let to = |s: Side| Rc::new(move |c: &mut Config| c.bar.keep(i, s)) as Change;
    l.pick(tr("Alignment"), "", &Side::ALL.map(|s| (part_name(s), now == s, to(s))));
}

fn pills(l: &mut List) {
    if fold(l, PILLS, tr("Pills"), tr("Memory, processor, disks, AI limits and the like")) {
        within(l, inside_pills);
    }
}
fn inside_pills(l: &mut List) {
    let bar = &l.ui.st.cfg.bar;
    let to = |s: Side| Rc::new(move |c: &mut Config| c.bar.align_pills(s)) as Change;
    let now = bar.pills_side.unwrap_or_default();
    l.pick(tr("Alignment"), tr("For each pill without one of its own"), &Side::ALL.map(|s| (part_name(s), now == s, to(s))));
    look(l, PILLS, &bar.skins.get(PILLS).cloned().unwrap_or_default());
    l.section(tr("Each pill"));
    for i in Island::PILLS.iter().copied().chain(l.ui.st.cfg.own.iter().map(|o| Island::Own(o.id))) {
        let id = i.id();
        let own = bar.skins.contains_key(&id);
        let sub = match (bar.order.contains(&i), own) {
            (false, _) => tr("Not on the bar"),
            (_, true) => tr("Has a look of its own"),
            _ => tr("Looks like the others"),
        };
        if fold(l, &id, island_name(l.ui.st, i), sub) {
            within(l, |l| inside_pill(l, i));
        }
    }
}
/// What a pill can show, whether it does, and how to change that.
pub fn choices(st: &State, i: Island) -> Vec<(&'static str, bool, Change)> {
    let bar = &st.cfg.bar;
    let name = |part| match part {
        "ring" => tr("Ring"),
        "icon" => tr("Icon"),
        "number" => tr("Number"),
        "amount" => tr("Amount"),
        "graph" => tr("Graph"),
        "download" => tr("Download"),
        "upload" => tr("Upload"),
        "week" => tr("Last seven days"),
        "apps" => tr("Apps"),
        "time" => tr("Time"),
        "graphics" => tr("Graphics memory"),
        _ => tr("Name"),
    };
    if i == Island::Ai {
        let all = [(tr("Only rings"), Detail::Rings), (tr("Numbers"), Detail::Numbers), (tr("Names too"), Detail::Names)];
        return all.map(|(n, d)| (n, st.cfg.ai.detail == d, Rc::new(move |c: &mut Config| c.ai.detail = d) as Change)).into();
    }
    i.parts().iter().map(|p| (name(*p), bar.has(i, p), Rc::new(move |c: &mut Config| c.bar.toggle_part(i, p)) as Change)).collect()
}
/// Which number of the disk is on the bar.
pub fn disk(st: &State) -> Vec<(&'static str, bool, Change)> {
    let all = [(tr("Free space"), DiskShows::Free), (tr("Percentage used"), DiskShows::Used), (tr("Activity"), DiskShows::Activity)];
    all.map(|(n, d)| (n, st.cfg.bar.disk == d, Rc::new(move |c: &mut Config| c.bar.disk = d) as Change)).into()
}
fn inside_pill(l: &mut List, i: Island) {
    let (bar, id) = (&l.ui.st.cfg.bar, i.id());
    shown(l, i);
    let to = |s: Option<Side>| Rc::new(move |c: &mut Config| c.bar.align(i, s)) as Change;
    let now = bar.aligned.contains(&i).then(|| bar.side(i));
    let [a, b, c] = Side::ALL.map(|s| (part_name(s), now == Some(s), to(Some(s))));
    l.pick(tr("Alignment"), tr("Default: where the pills are"), &[(tr("Default"), now.is_none(), to(None)), a, b, c]);
    let now = choices(l.ui.st, i);
    if i == Island::Ai {
        l.pick(tr("How much to show"), "", &now);
    } else {
        now.into_iter().for_each(|(name, on, set)| l.switch(name, "", on, Act::Set(set)));
    }
    look(l, &id, &bar.skin(i));
    if i == Island::Disk {
        l.pick(tr("It shows"), "", &disk(l.ui.st));
    }
    if i != Island::Wallpaper {
        icon(l, tr("Icon"), if matches!(i, Island::Own(_)) { tr("Its name") } else { tr("The usual one") }, &id);
    }
    if bar.skins.contains_key(&id) {
        let k = id.clone();
        l.button(tr("Look like the other pills"), "", tr("Reset"), set(move |c| drop(c.bar.skins.remove(&k))));
    }
}

/// Background and what happens under the pointer.
fn look(l: &mut List, key: &str, skin: &Skin) {
    let name = key.to_string();
    let dress = move |f: Rc<dyn Fn(&mut Skin)>| {
        let k = name.clone();
        Rc::new(move |c: &mut Config| c.bar.dress(&k, |s| f(s))) as Change
    };
    let fill = |f: Fill| dress(Rc::new(move |s| s.fill = f));
    let fills = [(tr("Glass"), Fill::Glass), (tr("Shaded"), Fill::Shade), (tr("Colour"), Fill::Colour), (tr("Outline"), Fill::Outline), (tr("None"), Fill::None)];
    l.pick(tr("Background"), "", &fills.map(|(n, f)| (n, skin.fill == f, fill(f))));
    if matches!(key, "apps" | "folders" | "tray" | PILLS) {
        let (least, most) = Skin::SPACES;
        let sub = if skin.space == 0.0 { tr("The usual").to_string() } else { format!("{:+} px", skin.space) };
        if let Some(q) = l.row(tr("Spacing"), &sub, 230.0) {
            let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
            l.ui.slider(r, (skin.space - least) / (most - least), None, tr("Spacing"), Slide::Space(key.into()));
        }
    }
    let auto = l.ui.st.pal.accent;
    if matches!(skin.fill, Fill::Shade | Fill::Colour | Fill::Outline) {
        let to = dress.clone();
        swatches(l, &format!("{key} colour"), tr("Colour of the background"), "", &skin.colour, auto, Rc::new(move |v| to(Rc::new(move |s| s.colour.clone_from(&v)))));
    }
    let toggles: [(&str, bool, Change); 3] = [
        (tr("Highlight"), skin.highlight, dress(Rc::new(|s| s.highlight ^= true))),
        (tr("Zoom"), skin.zoom, dress(Rc::new(|s| s.zoom ^= true))),
        (tr("Rise"), skin.rise, dress(Rc::new(|s| s.rise ^= true))),
    ];
    if let Some(q) = l.row(tr("Under the pointer"), tr("Choose as many as you like"), 330.0) {
        let r = rect(q.right() - 330.0, q.cy() - 17.0, 330.0, 34.0);
        for ((name, on, f), r) in toggles.into_iter().zip(r.columns(3, 6.0)) {
            let c = l.ui.c;
            l.ui.p.fill(r, 11.0, c.well);
            let b = rect(r.x + 9.0, r.cy() - 8.0, 16.0, 16.0);
            l.ui.p.fill(b, 5.0, if on { c.accent } else { c.track });
            if on {
                l.ui.p.icon(g::CHECK, b, 10.0, c.on_accent);
            }
            l.ui.text(name, rect(r.x + 32.0, r.y, r.w - 36.0, r.h), 12.5, 400, c.text);
            l.ui.spot(r, name, 11.0, Act::Set(f)).role = Role::Toggle(on);
        }
    }
    if skin.highlight {
        let glow = l.ui.st.pal.glow.alpha(1.0);
        swatches(l, &format!("{key} hover"), tr("Colour of the highlight"), "", &skin.hover, glow, Rc::new(move |v| dress(Rc::new(move |s| s.hover.clone_from(&v)))));
    }
}
fn icon(l: &mut List, title: &str, auto: &str, key: &str) {
    let now = l.ui.st.cfg.bar.skins.get(key).map_or(String::new(), |s| s.icon.clone());
    let k = key.to_string();
    icons(l, title, auto, None, &now, &|v| {
        let k = k.clone();
        set(move |c| c.bar.dress(&k, |s| s.icon.clone_from(&v)))
    });
}
/// All signs to choose from. `own`: whose picture may come from a file.
fn icons(l: &mut List, title: &str, auto: &str, own: Option<Act>, now: &str, to: &dyn Fn(String) -> Act) {
    const COLS: usize = 12;
    let n = glyphs::ALL.len() + 1 + own.is_some() as usize;
    let cell = 42.0;
    let Some(r) = l.block(34.0 + n.div_ceil(COLS) as f32 * cell + 14.0) else { return };
    let c = l.ui.c;
    let r = r.inset(0.0, 3.0);
    l.ui.p.fill(r, 14.0, c.card);
    let mut a = r.inset(16.0, 6.0);
    l.ui.text(title, a.cut_top(30.0), 13.5, 400, c.text);
    let w = a.w / COLS as f32;
    let mut at = 0;
    let mut tile = |ui: &mut Ui, label: &str, sign: char, on: bool, act: Act| {
        let q = rect(a.x + (at % COLS) as f32 * w, a.y + (at / COLS) as f32 * cell, w, cell).center(36.0, 36.0);
        at += 1;
        ui.p.fill(q, 10.0, if on { c.accent } else { c.well });
        ui.p.icon(sign, q, 16.0, if on { c.on_accent } else { c.text });
        let s = ui.spot(q, label, 10.0, act);
        s.role = Role::Radio(on);
        s.tip = Some(label.into());
    };
    tile(l.ui, auto, g::RESTART, now.is_empty(), to(String::new()));
    for (name, sign) in glyphs::ALL {
        tile(l.ui, name, *sign, now == *name, to(name.to_string()));
    }
    if let Some(act) = own {
        tile(l.ui, tr("A picture of your own…"), g::PICTURE, glyphs::picture(now).is_some(), act);
    }
}

pub fn purpose_name(p: Purpose) -> &'static str {
    match p {
        Purpose::Own => tr("Only what I add"),
        Purpose::Games => tr("Games"),
        Purpose::Ai => tr("AI"),
        Purpose::Development => tr("Development"),
        Purpose::Creative => tr("Creative"),
        Purpose::Internet => tr("Internet"),
        Purpose::Chat => tr("Chat and mail"),
        Purpose::Media => tr("Music and video"),
        Purpose::Office => tr("Office"),
        Purpose::Tools => tr("Tools"),
        Purpose::Words => tr("Something else…"),
    }
}

fn folders(l: &mut List) {
    let st = l.ui.st;
    l.section(tr("Your folders"));
    for (n, f) in st.cfg.bar.folders.iter().enumerate() {
        let count = plural(f.apps.len() as u64, "app", "apps", ["aplikacja", "aplikacje", "aplikacji"]);
        let sub = if f.kind == Purpose::Own { count } else { format!("{count} · {}", tr("fills itself")) };
        if fold(l, &format!("folder:{n}"), &f.name, &sub) {
            within(l, |l| inside_folder(l, n, f));
        }
    }
    l.button(tr("New folder"), "", tr("Create"), Act::NewFolder(None));
}
fn inside_folder(l: &mut List, n: usize, f: &Folder) {
    l.button(tr("Apps in it"), tr("Add or take out by hand"), tr("Add apps…"), Act::AddApps(Some(n)));
    purpose(l, n, f);
    let now = f.among;
    l.pick(
        tr("Place"),
        tr("Among the pinned apps you can drag it where you like"),
        &[
            (tr("With the folders"), now.is_none(), Rc::new(move |c: &mut Config| c.bar.seat(n, None))),
            (tr("Among pinned apps"), now.is_some(), Rc::new(move |c: &mut Config| c.bar.seat(n, now.or(Some(0))))),
        ],
    );
    icons(l, tr("Icon"), tr("The apps in it"), Some(Act::ChooseIcon(format!("folder:{n}"))), &f.icon, &|v| set(move |c| c.bar.folders.get_mut(n).into_iter().for_each(|f| f.icon.clone_from(&v))));
    l.button(tr("Delete the folder"), tr("The apps stay on this PC"), tr("Delete"), Act::DropFolder(n));
}
/// What the folder is for, and the words for a model if it is something of one's own.
fn purpose(l: &mut List, n: usize, f: &Folder) {
    const COLS: usize = 4;
    let rows = Purpose::ALL.len().div_ceil(COLS) as f32;
    if let Some(r) = l.block(56.0 + rows * 38.0 + 14.0) {
        let c = l.ui.c;
        let r = r.inset(0.0, 3.0);
        l.ui.p.fill(r, 14.0, c.card);
        let mut a = r.inset(16.0, 8.0);
        l.ui.text(tr("What is this folder for?"), a.cut_top(22.0), 13.5, 400, c.text);
        l.ui.text(tr("It finds the apps that fit, also those you install later"), a.cut_top(20.0), 12.0, 400, c.faint);
        a.cut_top(6.0);
        for line in Purpose::ALL.chunks(COLS) {
            for (p, r) in line.iter().zip(a.cut_top(38.0).columns(COLS, 6.0)) {
                let (r, on, name) = (r.inset(0.0, 2.0), f.kind == *p, purpose_name(*p));
                l.ui.p.fill(r, 11.0, if on { c.accent } else { c.well });
                let ink = if on { c.on_accent } else { c.text };
                let mut q = r.inset(10.0, 0.0);
                l.ui.p.icon(glyphs::find(p.glyph()).unwrap_or(g::FOLDER), q.cut_left(18.0), 13.0, ink);
                q.cut_left(6.0);
                l.ui.text(name, q, 12.5, if on { 600 } else { 400 }, ink);
                l.ui.spot(r, name, 11.0, Act::Purpose(n, *p)).role = Role::Radio(on);
            }
        }
    }
    if f.kind != Purpose::Words {
        return;
    }
    let st = l.ui.st;
    l.field(tr("In your own words"), "", Field::Words, tr("e.g. 3D printing"));
    match st.cfg.models.chosen() {
        None => l.button(tr("A model decides which apps fit"), tr("Add one first; it can run on this PC"), tr("AI models"), Act::Open(What::Settings(Page::Models))),
        Some(m) => {
            let busy = st.asking == Some(n);
            let title = format!("{} {}", tr("Ask"), m.name);
            let sub = match &st.asked {
                _ if busy => tr("Thinking…").to_string(),
                Some((k, s)) if *k == n => s.clone(),
                _ if smooth_core::llm::at_home(m) => tr("The names of your apps stay in your own network").into(),
                _ => tr("Sends the names of your apps to this service").into(),
            };
            l.button(&title, &sub, if busy { "…" } else { tr("Find apps") }, if busy { Act::None } else { Act::AskFolder(n) });
        }
    }
}

/// A folder's picture on its own panel and in lists.
pub fn draw_folder(ui: &Ui, f: &Folder, r: smooth_core::Rect) {
    draw_sprite(ui.p, &ui.c, &folder_tile(ui.st, &ui.c, f), r);
}
