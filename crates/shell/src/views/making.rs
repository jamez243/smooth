//! Settings of what the user makes: pills, modes and themes. And the panels of those pills.
use super::bar::{load_color, percent};
use super::settings::List;
use crate::making::keeps_key;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Config, Island, Own};
use smooth_core::i18n::tr;
use smooth_core::{local, own, rect, Rect};
use std::rc::Rc;

fn every(s: u32) -> String {
    match s {
        0..60 => format!("{s} s"),
        60..3600 => format!("{} min", s / 60),
        _ => format!("{} h", s / 3600),
    }
}

pub fn pills(l: &mut List) {
    let st = l.ui.st;
    if let Some(m) = &st.making {
        return form(l, m);
    }
    l.note(tr("A pill can show anything that has an address or that a script can say: a sensor of Home Assistant, a price, how many mails wait. Smooth asks only while the pill can be seen."));
    l.section(tr("Your pills"));
    for o in &st.cfg.own {
        let Some(r) = l.block(62.0) else { continue };
        let c = l.ui.c;
        let r = r.inset(0.0, 3.0);
        l.ui.p.fill(r, 14.0, c.card);
        let mut q = r.inset(14.0, 0.0);
        l.ui.icon_button(q.cut_right(34.0).center(32.0, 32.0), g::DELETE, &format!("{}: {}", tr("Remove"), o.name), Act::OwnRemove(o.id));
        l.ui.icon_button(q.cut_right(38.0).center(32.0, 32.0), g::EDIT, &format!("{}: {}", tr("Change"), o.name), Act::OwnEdit(o.id));
        l.ui.right(&shown(st, o), q.cut_right(150.0).inset(8.0, 0.0), 13.5, 600, c.text);
        l.ui.text(&o.name, rect(q.x, r.y + 9.0, q.w, 20.0), 13.5, 600, c.text);
        l.ui.text(&format!("{} · {}", every(o.seconds), o.from), rect(q.x, r.y + 29.0, q.w, 18.0), 12.0, 400, c.faint);
    }
    l.section(tr("Ask for one"));
    let w = &st.wishing;
    match st.cfg.models.chosen() {
        Some(m) => {
            l.wide_field(tr("What should it show?"), Field::OwnWish, tr("e.g. the price of Bitcoin in dollars"));
            w.said.iter().for_each(|s| l.note(s));
            let waits = w.waits.is_some();
            let sub = if waits { tr("Asking… a model on your own PC can take some minutes").into() } else { crate::ask::whom(m) };
            l.button(&format!("{} {}", tr("Ask"), m.name), &sub, if waits { "…" } else { tr("Make it") }, if waits { Act::None } else { Act::OwnWish });
            l.note(tr("It finds a free source, and Smooth tries it at once. Or it writes a small script, which you read before it runs."));
        }
        None => l.button(tr("Say what you want to see"), tr("A model makes the pill. Add one first; it can run on this PC"), tr("AI models"), Act::Open(What::Settings(Page::Models))),
    }
    l.section(tr("Or make one yourself"));
    l.button(tr("From an address"), tr("What a server answers"), tr("Add"), Act::OwnNew(String::new()));
    l.button(tr("Home Assistant"), tr("A sensor in your home"), tr("Add"), Act::OwnNew("http://homeassistant.local:8123/api/states/sensor.name".into()));
    l.button(tr("From a script"), tr("The first line that a program or script on this PC writes"), tr("Choose"), Act::OwnScript);
    if !st.cfg.own.is_empty() {
        l.note(tr("Where they stand and what they look like: Areas of the bar, Pills."));
    }
}
fn form(l: &mut List, m: &Making) {
    let st = l.ui.st;
    let from = st.draft(Field::OwnFrom);
    let script = m.script.is_some() || !from.is_empty() && own::script(&Own { from: from.into(), ..Default::default() });
    l.section(if m.saved.is_some() { tr("Change a pill") } else { tr("A new pill") });
    if !m.note.is_empty() {
        l.note(&format!("{} {}", tr("The model says:"), m.note));
    }
    for (f, label, hint) in [
        (Field::OwnName, tr("Name"), tr("Living room")),
        (Field::OwnFrom, tr("Address or script"), "https://"),
        (Field::OwnPath, tr("Which value"), tr("Empty for the usual one, or e.g. attributes.temperature")),
        (Field::OwnUnit, tr("Written after it"), "°C"),
    ] {
        // A script from a model has no address yet, and says one thing only.
        if m.script.is_none() || !matches!(f, Field::OwnFrom | Field::OwnPath) {
            l.wide_field(label, f, hint);
        }
    }
    if !script {
        l.wide_field(tr("API key (optional)"), Field::OwnKey, if keeps_key(m) { tr("Leave empty to keep the saved one") } else { tr("Only if the server asks for one") });
    }
    let v = own::EVERY.map(|s| (every(s), s));
    let v: Vec<_> = v.iter().map(|(n, s)| (n.as_str(), m.own.seconds == *s, *s)).collect();
    if let Some(q) = l.row(tr("Ask again after"), "", 372.0) {
        let items: Vec<_> = v.iter().map(|(n, on, s)| (n.to_string(), *on, Act::OwnEvery(*s))).collect();
        l.ui.segments(rect(q.right() - 372.0, q.cy() - 17.0, 372.0, 34.0), &items);
    }
    if let Some(text) = &m.script {
        l.section(tr("The script it wrote"));
        code(l, text);
        l.note(tr("It has not run yet. “Try it” and “Save” run it with your rights, so read it first. If you do not understand it, press Cancel."));
    } else if script {
        l.note(tr("Smooth runs this file with your rights every time. Use only one you trust."));
    } else {
        l.note(tr("Windows keeps the key in its Credential Manager, not in the settings file."));
        if from.contains("/api/states/") {
            l.note(tr("Home Assistant: put the entity ID at the end of the address. The key is a long-lived access token; you make one there on your profile page, under Security."));
        }
    }
    let (title, sub, again) = match &m.test {
        Test::Rest => (tr("Not tried yet").to_string(), String::new(), true),
        Test::Running => (tr("Asking…").into(), String::new(), false),
        Test::Good(s) => (format!("{s} {}", st.draft(Field::OwnUnit)), tr("This is what the pill will show").into(), true),
        Test::Bad(s) => (tr("That did not work").into(), s.clone(), true),
    };
    l.button(&title, &sub, if again { tr("Try it") } else { "…" }, if again { Act::OwnTry } else { Act::None });
    if let Some(p) = &m.problem {
        l.note(p);
    }
    l.a.cut_top(8.0);
    if let Some(mut r) = l.block(40.0) {
        l.ui.button(r.cut_right(130.0), None, tr("Save"), Kind::Primary, Act::OwnSave);
        l.ui.button(r.cut_left(110.0), None, tr("Cancel"), Kind::Normal, Act::OwnCancel);
    }
}

/// A text as it is, every line of it.
fn code(l: &mut List, text: &str) {
    let w = l.a.w - 28.0;
    let h = l.ui.p.shared().measure(text, 12.5, 400, Some(w)).1;
    if let Some(r) = l.block(h + 24.0) {
        let c = l.ui.c;
        l.ui.p.fill(r, 14.0, c.well);
        l.ui.para(text, rect(r.x + 14.0, r.y + 12.0, w, h + 1.0), 12.5, c.text);
    }
}

pub fn modes(l: &mut List) {
    let m = &l.ui.st.cfg.modes;
    l.note(tr("A mode is a bar of its own: its pinned apps, folders, pills and looks. What you change on the bar belongs to the mode you are in."));
    if m.list.is_empty() {
        l.button(tr("Work, Gaming and Stream"), tr("Three to begin with, all like the bar you have now"), tr("Set up"), Act::ModesSetUp);
    }
    if !m.list.is_empty() {
        l.section(tr("Your modes"));
    }
    for x in &m.list {
        let Some(r) = l.block(50.0) else { continue };
        let c = l.ui.c;
        let r = r.inset(0.0, 3.0);
        let on = m.current == x.name;
        l.ui.p.fill(r, 14.0, c.card);
        let mut q = r.inset(14.0, 0.0);
        let name = x.name.clone();
        l.ui.icon_button(q.cut_right(34.0).center(32.0, 32.0), g::DELETE, &format!("{}: {}", tr("Remove"), x.name), Act::Set(Rc::new(move |c: &mut Config| c.drop_mode(&name))));
        let dot = q.cut_left(22.0);
        l.ui.p.ring(dot.cx(), dot.cy(), 8.0, 1.8, 1.0, if on { c.accent } else { c.dim }, c.track);
        if on {
            l.ui.p.circle(dot.cx(), dot.cy(), 4.2, c.accent);
        }
        q.cut_left(12.0);
        l.ui.text(&x.name, q, 13.5, if on { 600 } else { 400 }, c.text);
        l.ui.spot(rect(r.x, r.y, r.w - 52.0, r.h), &x.name, 14.0, Act::Enter(x.name.clone())).role = Role::Radio(on);
    }
    if !m.list.is_empty() {
        l.section(tr("While a game runs"));
        let to = |n: &str| {
            let n = n.to_string();
            Act::Set(Rc::new(move |c: &mut Config| c.modes.game.clone_from(&n)))
        };
        for x in std::iter::once("").chain(m.list.iter().map(|x| x.name.as_str())) {
            let on = m.game == x;
            l.switch(if x.is_empty() { tr("Change nothing") } else { x }, "", on, to(x));
        }
        l.note(tr("Smooth goes to that mode when a game fills a screen, and back when it ends. The bar then stays on your other screens."));
    }
    l.section(tr("A new one"));
    l.field(tr("Name"), tr("Starts as a copy of the bar you have now"), Field::Mode, tr("Name, then Enter"));
    l.note(tr("Also with a right click on the bar, or in Start: type “gaming mode”."));
}

pub fn themes(l: &mut List) {
    let t = &l.ui.st.themes;
    l.section(tr("Themes"));
    l.button(tr("Save this look"), tr("Colours, glass, sizes and shapes in one file. No apps, no names"), tr("Save as"), Act::ThemeSave);
    l.button(tr("Open a theme"), tr("A file you saved, or one from somebody else"), tr("Open"), Act::ThemeOpen);
    match l.ui.st.cfg.models.chosen() {
        Some(m) => {
            l.wide_field(tr("Describe one"), Field::Wish, tr("e.g. a warm evening by the sea"));
            // Above the button, where nobody who presses it can miss it.
            t.said.iter().for_each(|s| l.note(s));
            let (title, sub) = (format!("{} {}", tr("Ask"), m.name), crate::ask::whom(m));
            let sub = if t.waits { tr("Asking… a model on your own PC can take some minutes").into() } else { sub };
            l.button(&title, &sub, if t.waits { "…" } else { tr("Make it") }, if t.waits { Act::None } else { Act::ThemeWish });
        }
        None => {
            t.said.iter().for_each(|s| l.note(s));
            l.button(tr("Describe one"), tr("A model makes it. Add one first; it can run on this PC"), tr("AI models"), Act::Open(What::Settings(Page::Models)))
        }
    }
    if t.before.is_some() {
        l.button(tr("The look before"), "", tr("Undo"), Act::ThemeUndo);
    }
}

// On the bar and above it.

pub fn find(st: &State, id: u8) -> Option<&Own> {
    st.cfg.own.iter().find(|o| o.id == id)
}
/// The value with its unit, or a sign that there is none.
pub fn shown(st: &State, o: &Own) -> String {
    match st.readings.get(&o.id).and_then(|r| r.value.as_deref()) {
        Some(v) if o.unit.is_empty() => v.into(),
        Some(v) if o.unit.starts_with(['%', '°']) => format!("{v}{}", o.unit),
        Some(v) => format!("{v} {}", o.unit),
        None => "–".into(),
    }
}

const PAD: f32 = 18.0;
pub fn size(st: &State, i: Island) -> (f32, f32) {
    match i {
        Island::Own(_) => (320.0, 204.0),
        _ => match &st.local {
            Some(s) if !s.models.is_empty() => (360.0, 158.0 + s.models.len().min(6) as f32 * 54.0),
            Some(_) => (360.0, 200.0),
            None => (340.0, 190.0),
        },
    }
}
pub fn draw(ui: &mut Ui, i: Island) {
    let a = ui.p.area().inset(PAD, PAD);
    match i {
        Island::Own(id) => own_panel(ui, a, id),
        _ => model(ui, a),
    }
}
fn own_panel(ui: &mut Ui, mut a: Rect, id: u8) {
    let (st, c) = (ui.st, ui.c);
    let Some(o) = find(st, id) else { return };
    let mut top = a.cut_top(28.0);
    ui.icon_button(top.cut_right(30.0), g::EDIT, tr("Change"), Act::OwnEdit(id));
    ui.text(&o.name, top, 15.0, 600, c.text);
    a.cut_top(6.0);
    let foot = a.cut_bottom(34.0);
    a.cut_bottom(10.0);
    ui.card(a);
    let q = a.inset(16.0, 12.0);
    let r = st.readings.get(&id);
    ui.text(&shown(st, o), rect(q.x, q.y, q.w, 36.0), 26.0, 600, c.text);
    let (line, ink) = match r {
        Some(Reading { trouble: Some(t), .. }) => (t.clone(), c.bad),
        Some(r) if r.at > 0 => (format!("{} {}", tr("As of"), st.clock(smooth_core::date::minutes(r.at))), c.dim),
        _ => (tr("Asking…").into(), c.dim),
    };
    ui.text(&line, rect(q.x, q.bottom() - 20.0, q.w, 18.0), 12.5, 400, ink);
    ui.button(foot, None, tr("Ask now"), Kind::Normal, Act::OwnAsk(id));
}
fn model(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut top = a.cut_top(24.0);
    let Some(s) = &st.local else {
        ui.text(tr("Local model"), top, 15.0, 600, c.text);
        a.cut_top(8.0);
        ui.button(a.cut_bottom(34.0), None, tr("AI models"), Kind::Normal, Act::Open(What::Settings(Page::Models)));
        ui.para(tr("Add one that runs on this PC with Unsloth, Ollama or LM Studio. Then this shows what is loaded."), a, 13.0, c.dim);
        return;
    };
    let w = ui.p.measure(&s.name, 12.5, 400).min(150.0) + 4.0;
    ui.right(&s.name, top.cut_right(w), 12.5, 400, c.dim);
    ui.text(tr("Local model"), top, 15.0, 600, c.text);
    a.cut_top(8.0);
    let foot = a.cut_bottom(18.0);
    if let Some((used, total)) = s.card {
        let mut r = a.cut_bottom(48.0);
        let mut t = r.cut_top(24.0);
        ui.right(&format!("{} / {}", bytes(used), bytes(total)), t.cut_right(150.0), 12.0, 400, c.dim);
        ui.text(tr("Graphics memory"), t, 12.5, 400, c.dim);
        let v = used as f32 / total.max(1) as f32;
        let b = rect(r.x, r.y + 2.0, r.w, 7.0);
        ui.p.fill(b, 3.5, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v.min(1.0)).max(7.0), b.h), 3.5, load_color(&c, v));
    }
    let pace = st.pace.map(|p| tr("Last answer: about {} tokens a second").replace("{}", &format!("{p:.0}")));
    ui.text(pace.as_deref().unwrap_or(tr("The speed shows after the first answer")), foot, 12.0, 400, c.faint);
    if s.models.is_empty() {
        let text = s.trouble.as_deref().unwrap_or(tr("Nothing is loaded"));
        ui.para(text, rect(a.x, a.y + 4.0, a.w, a.h - 4.0), 13.0, c.dim);
    }
    for m in s.models.iter().take(6) {
        let r = a.cut_top(54.0).inset(0.0, 3.0);
        ui.card(r);
        let mut q = r.inset(12.0, 0.0);
        let busy = st.stopping.as_deref() == Some(m.id.as_str());
        ui.button(q.cut_right(74.0).center(74.0, 30.0), None, if busy { "…" } else { tr("Stop") }, Kind::Normal, if busy { Act::None } else { Act::StopModel(m.id.clone()) }).tip =
            Some(tr("Frees its memory").into());
        q.cut_right(8.0);
        match m.vram {
            Some(v) => {
                ui.text(local::short(&m.name), rect(q.x, r.y + 6.0, q.w, 18.0), 13.5, 600, c.text);
                ui.text(&bytes(v), rect(q.x, r.y + 24.0, q.w, 18.0), 12.0, 400, c.dim);
            }
            None => ui.text(local::short(&m.name), q, 13.5, 600, c.text),
        }
    }
}
/// What the pill of the local model says: its name, and how full the card is.
pub fn model_line(st: &State) -> (String, Option<String>) {
    match &st.local {
        Some(s) => match s.models.first() {
            Some(m) => (local::short(&m.name).chars().take(24).collect(), s.card.map(|(u, t)| percent(u as f32 / t.max(1) as f32))),
            None => (tr("No model").into(), None),
        },
        None => (tr("Local model").into(), None),
    }
}
