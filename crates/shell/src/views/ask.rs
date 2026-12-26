//! A conversation with the model: what was asked, what it said, and what it could do.
use crate::ask::{describe, whom};
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{long_date, tr};
use smooth_core::{rect, Rect};

pub use super::bar::degrees;
pub use super::widgets::sky_name as sky;

const PAD: f32 = 18.0;
const W: f32 = 780.0;
const H: f32 = 640.0;
/// The earlier conversations, left of this one.
const SIDE: f32 = 236.0;
const ROW: f32 = 48.0;
const HEAD: f32 = 40.0;
const FOOT: f32 = 40.0;
const PIC: f32 = 130.0;
const SIZE: f32 = 13.5;
const GAP: f32 = 14.0;
const OFFER: f32 = 30.0;
/// Around the words of the user.
const IN: (f32, f32) = (13.0, 8.0);

/// Where everything said goes, and how tall it is together. The last place is for what comes after it.
fn places(st: &State, sh: &Shared, w: f32) -> (Vec<Rect>, f32) {
    let mut y = 0.0;
    let mut v = vec![];
    for t in &st.talk.turns {
        let r = if t.mine {
            let (tw, th) = sh.measure(&t.text, SIZE, 400, Some(w * 0.8));
            let bw = (tw.ceil() + 1.0 + 2.0 * IN.0).min(w);
            rect(w - bw, y, bw, th + 2.0 * IN.1)
        } else {
            rect(0.0, y, w, sh.measure(&t.text, SIZE, 400, Some(w)).1 + 2.0)
        };
        y += r.h + GAP;
        v.push(r);
    }
    let last = match &st.talk {
        t if t.waits.is_some() => 22.0,
        Talk { failed: Some(e), .. } => sh.measure(e, 12.5, 400, Some(w)).1 + 4.0,
        t => t.offer.len() as f32 * OFFER + if t.offer.is_empty() { 0.0 } else { 44.0 },
    };
    v.push(rect(0.0, y, w, last));
    (v, if last > 0.0 { y + last } else { (y - GAP).max(0.0) })
}

/// How far down its heading and how far in its list reach, by which its window is dragged.
pub const HANDLE: (f32, f32) = (PAD + HEAD, SIDE);
/// Its size in a window of its own.
pub fn fit(w: f32, h: f32) -> (f32, f32) {
    (W.min(w - 24.0), H.min(h - 90.0))
}
pub fn size(ctx: Ctx) -> (f32, f32) {
    fit(ctx.w, ctx.h)
}
/// How many of the earlier conversations fit.
pub fn rows(ctx: Ctx) -> usize {
    ((size(ctx).1 - 2.0 * PAD - HEAD - 12.0) / ROW).max(1.0) as usize
}
/// Whether this place, from the left edge of the panel, is over the list.
pub fn in_list(x: f32) -> bool {
    x < SIDE
}
fn when(st: &State, at: i64) -> String {
    let d = Date::of(at);
    if d == st.today() {
        st.clock(minutes(at))
    } else {
        // Without the day of the week.
        long_date(d).split_once(", ").map_or(String::new(), |x| x.1.into())
    }
}
fn list(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut new = a.cut_top(HEAD);
    let (all, n) = (&st.chats.list, rows(ui.ctx));
    let from = st.chats_from.min(all.len().saturating_sub(n));
    if all.len() > n {
        for (glyph, label, to) in [(g::DOWN, tr("Earlier ones"), (from + n).min(all.len() - n)), (g::UP, tr("Later ones"), from.saturating_sub(n))] {
            ui.icon_button(new.cut_right(30.0).center(28.0, 28.0), glyph, label, if to == from { Act::None } else { Act::ChatsFrom(to) }).tip = Some(label.into());
        }
        new.cut_right(4.0);
    }
    ui.button(new.inset(0.0, 2.0), Some(g::ADD), tr("New conversation"), Kind::Normal, Act::AskNew);
    a.cut_top(12.0);
    if all.is_empty() {
        let text = if st.cfg.models.forget { tr("Conversations are not kept. You can change that in the settings, under AI models.") } else { tr("What you ask is kept here, on this PC.") };
        ui.para(text, a.inset(4.0, 4.0), 12.5, c.faint);
        return;
    }
    for x in all.iter().skip(from).take(n) {
        let r = a.cut_top(ROW).inset(0.0, 2.0);
        let on = x.id == st.talk.id;
        if on {
            ui.p.fill(r, 12.0, c.card);
        }
        let mut q = r.inset(12.0, 0.0);
        let bin = q.cut_right(24.0);
        let title = x.title();
        ui.text(&title, rect(q.x, r.y + 5.0, q.w, 18.0), 13.0, if on { 600 } else { 400 }, c.text);
        ui.text(&when(st, x.at), rect(q.x, r.y + 23.0, q.w, 16.0), 11.5, 400, c.faint);
        ui.spot(rect(r.x, r.y, r.w - 36.0, r.h), &title, 12.0, Act::Chat(x.id)).role = Role::Radio(on);
        ui.p.icon(g::DELETE, bin, 12.0, c.faint);
        ui.spot(bin.center(28.0, 28.0), &format!("{}: {title}", tr("Forget")), 14.0, Act::ChatForget(x.id)).tip = Some(tr("Forget").into());
    }
}

pub fn draw(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let model = st.cfg.models.chosen();
    let mut a = ui.p.area();
    let side = a.cut_left(SIDE);
    ui.p.fill(rect(side.right(), side.y + PAD, 1.0, side.h - 2.0 * PAD), 0.0, c.track);
    list(ui, side.inset(PAD - 6.0, PAD));
    let mut a = a.inset(PAD, PAD);
    let mut head = a.cut_top(HEAD);
    let pinned = st.pins().iter().any(|p| p == CHAT);
    let pin = if pinned { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(CHAT.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(CHAT.into())) };
    let place = if st.chat_out { (g::AWAY, tr("Put away"), Act::Stow) } else { (g::POP_OUT, tr("In a window of its own"), Act::PopOut) };
    for (glyph, label, act) in [(g::CLOSE, tr("Close"), Act::Close), place, (g::SETTINGS, tr("AI models"), Act::Open(What::Settings(Page::Models)))].into_iter().chain(st.chat_out.then_some(pin)) {
        ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), glyph, label, act).tip = Some(label.into());
    }
    let sign = head.cut_left(36.0).center(36.0, 36.0);
    ui.p.fill(sign, 12.0, c.accent);
    ui.p.icon(g::ROBOT, sign, 17.0, c.on_accent);
    head.cut_left(12.0);
    ui.text(tr("Ask"), rect(head.x, head.y, head.w, 21.0), 15.0, 600, c.text);
    let to = model.map_or(tr("No model yet").into(), whom);
    ui.text(&to, rect(head.x, head.y + 21.0, head.w, 17.0), 12.0, 400, c.dim);
    a.cut_top(12.0);
    if let Some(p) = &st.talk.picture {
        let r = a.cut_top(PIC);
        a.cut_top(12.0);
        ui.p.fill(r, 14.0, c.well);
        if let Some(b) = st.icon(&format!("{}{p}", crate::icons::BIG)) {
            ui.p.image_fit(&b, r.inset(6.0, 6.0), 1.0);
        }
    }
    let mut foot = a.cut_bottom(FOOT);
    if model.is_none() {
        // The day can be read without one.
        if st.talk.turns.is_empty() {
            ui.empty(a, g::ROBOT, tr("There is no model to ask"), tr("One on this PC will do, or an account somewhere"));
        }
        ui.button(foot, None, tr("Add a model"), Kind::Primary, Act::Open(What::Settings(Page::Models)));
    } else {
        if st.talk.turns.iter().any(|t| !t.mine) {
            let b = foot.cut_right(38.0);
            ui.icon_button(b.center(34.0, 34.0), g::COPY, tr("Copy the answer"), Act::AskCopy).tip = Some(tr("Copy the answer").into());
            foot.cut_right(4.0);
        }
        let hint = match &st.talk {
            t if !t.turns.is_empty() => tr("Ask more"),
            t if t.picture.is_some() => tr("What do you want to know about it?"),
            _ => tr("Ask anything"),
        };
        ui.field(foot, Field::Ask, hint, None, 13.5);
        if st.talk.turns.is_empty() && st.talk.picture.is_none() {
            ui.empty(a, g::CHAT, tr("What is on your mind?"), tr("Type below and press Enter"));
        }
    }
    if !st.talk.turns.is_empty() {
        a.cut_bottom(14.0);
        let (v, h) = places(st, ui.p.shared(), a.w);
        // A long conversation begins at the last question.
        if let Some(n) = st.talk.turns.iter().rposition(|t| t.mine) {
            ui.out.heads.push((format!("turn{n}"), v[n].y, true));
        }
        ui.out.body = Some((a, h));
    }
}

pub fn body(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let (v, _) = places(st, ui.p.shared(), ui.p.area().w);
    for (t, r) in st.talk.turns.iter().zip(&v) {
        if t.mine {
            ui.p.fill(*r, 15.0, c.track);
            ui.para(&t.text, r.inset(IN.0, IN.1), SIZE, c.text);
        } else {
            ui.para(&t.text, *r, SIZE, c.text);
        }
    }
    let Some(mut r) = v.last().copied() else { return };
    if st.talk.waits.is_some() {
        ui.text(tr("Thinking…"), r, 13.0, 400, c.dim);
    } else if let Some(e) = &st.talk.failed {
        ui.para(e, r, 12.5, c.bad);
    } else if !st.talk.offer.is_empty() {
        for o in &st.talk.offer {
            let mut line = r.cut_top(OFFER);
            let (glyph, words) = describe(st, o);
            ui.p.icon(glyph, line.cut_left(24.0), 14.0, c.accent);
            line.cut_left(8.0);
            ui.text(&words, line, 13.0, 600, c.text);
        }
        r.cut_top(8.0);
        ui.button(r.cut_left(130.0), None, tr("Do it"), Kind::Primary, Act::Do(st.talk.offer.clone()));
    }
}
