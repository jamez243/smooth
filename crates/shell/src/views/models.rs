//! Settings of the models Smooth may ask: the list, and the four steps that add one.
use super::settings::List;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Config, Endpoint, Provider};
use smooth_core::i18n::tr;
use smooth_core::llm::{self, Key};
use smooth_core::rect;
use std::rc::Rc;

pub const STEPS: u8 = 4;

pub fn rows(l: &mut List) {
    let st = l.ui.st;
    if let Some(w) = &st.wizard {
        return wizard(l, w);
    }
    l.note(tr("A model answers questions, sums up what you copied or missed, looks at screenshots and sorts apps into folders. It runs on this PC, for example with Unsloth, Ollama or LM Studio, or at a service you have an account with. Smooth asks it only when you press a button that says so."));
    l.section(tr("Your models"));
    let models = &st.cfg.models;
    let chosen = models.chosen().map(|e| e.id.as_str());
    for e in &models.list {
        let Some(r) = l.block(62.0) else { continue };
        let c = l.ui.c;
        let r = r.inset(0.0, 3.0);
        let on = chosen == Some(e.id.as_str());
        l.ui.p.fill(r, 14.0, c.card);
        let mut q = r.inset(14.0, 0.0);
        let id = e.id.clone();
        l.ui.icon_button(q.cut_right(34.0).center(32.0, 32.0), g::DELETE, &format!("{}: {}", tr("Remove"), e.name), Act::ModelRemove(id.clone()));
        l.ui.icon_button(q.cut_right(38.0).center(32.0, 32.0), g::EDIT, &format!("{}: {}", tr("Change"), e.name), Act::ModelEdit(id.clone()));
        let dot = q.cut_left(22.0);
        l.ui.p.ring(dot.cx(), dot.cy(), 8.0, 1.8, 1.0, if on { c.accent } else { c.dim }, c.track);
        if on {
            l.ui.p.circle(dot.cx(), dot.cy(), 4.2, c.accent);
        }
        q.cut_left(12.0);
        l.ui.text(&e.name, rect(q.x, r.y + 9.0, q.w, 20.0), 13.5, 600, c.text);
        l.ui.text(&about(e), rect(q.x, r.y + 29.0, q.w, 18.0), 12.0, 400, c.faint);
        l.ui.spot(rect(r.x, r.y, r.w - 90.0, r.h), &e.name, 14.0, Act::Set(Rc::new(move |c: &mut Config| c.models.chosen.clone_from(&id)))).role = Role::Radio(on);
    }
    if models.list.len() > 1 {
        l.note(tr("The one with the dot answers."));
    }
    l.button(tr("Add model endpoint"), tr("OpenAI, Claude, Gemini, Unsloth, Ollama and others"), tr("Add"), Act::ModelNew);
    l.section(tr("Conversations"));
    let keep = !models.forget;
    l.switch(tr("Keep my conversations"), tr("In a file on this PC, the last hundred"), keep, Act::Set(Rc::new(move |c: &mut Config| c.models.forget = keep)));
    if !st.chats.list.is_empty() {
        l.button(tr("Forget all conversations"), "", tr("Forget"), Act::ChatsForget);
    }
}
fn about(e: &Endpoint) -> String {
    let at = e.url.split("//").nth(1).unwrap_or(&e.url).split('/').next().unwrap_or("");
    [e.provider.name(), &e.model, at].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn wizard(l: &mut List, w: &Wizard) {
    let st = l.ui.st;
    if let Some(r) = l.block(58.0) {
        let c = l.ui.c;
        let names = [tr("Provider"), tr("Test"), tr("Name"), tr("Save")];
        for (i, (name, q)) in names.into_iter().zip(r.columns(names.len(), 8.0)).enumerate() {
            let (i, done, now) = (i as u8, (i as u8) < w.step, i as u8 == w.step);
            let q = q.inset(0.0, 8.0);
            l.ui.p.fill(q, 13.0, if now { c.card } else { c.well });
            let (x, y) = (q.x + 22.0, q.cy());
            l.ui.p.circle(x, y, 11.0, if now || done { c.accent } else { c.track });
            let b = rect(x - 11.0, y - 11.0, 22.0, 22.0);
            if done {
                l.ui.p.icon(g::CHECK, b, 11.0, c.on_accent);
            } else {
                l.ui.center(&(i + 1).to_string(), b, 12.0, 600, if now { c.on_accent } else { c.dim });
            }
            l.ui.text(name, rect(q.x + 42.0, q.y, q.w - 46.0, q.h), 13.0, if now { 600 } else { 400 }, if now { c.text } else { c.dim });
        }
    }
    let e = &w.e;
    match w.step {
        0 => {
            l.section(tr("Endpoint type"));
            for line in Provider::ALL.chunks(3) {
                let Some(r) = l.block(44.0) else { continue };
                let c = l.ui.c;
                for (p, q) in line.iter().zip(r.columns(3, 8.0)) {
                    let (q, on) = (q.inset(0.0, 3.0), e.provider == *p);
                    l.ui.p.fill(q, 12.0, if on { c.accent } else { c.card });
                    l.ui.center(p.name(), q, 13.0, if on { 600 } else { 400 }, if on { c.on_accent } else { c.text });
                    l.ui.spot(q, p.name(), 12.0, Act::ModelType(*p)).role = Role::Radio(on);
                }
            }
            l.section(tr("Connection"));
            if e.provider == Provider::Codex {
                l.note(tr("Uses the Codex program on this PC and the ChatGPT account it is signed in with. No address and no key. If it is not signed in, run “codex login” in a terminal first."));
            } else {
                l.wide_field(tr("Base URL"), Field::ModelUrl, e.provider.url());
                let (label, hint) = match e.provider.key() {
                    Key::Must => (tr("API key"), tr("Paste your key")),
                    _ if e.provider == Provider::Unsloth => (tr("API key"), tr("From Unsloth: Settings, then API")),
                    _ => (tr("API key (optional)"), tr("Only if your server asks for one")),
                };
                l.wide_field(label, Field::ModelKey, if w.saved.is_some() { tr("Leave empty to keep the saved one") } else { hint });
                l.note(tr("Windows keeps the key in its Credential Manager, not in the settings file."));
            }
        }
        1 => {
            l.section(tr("Connection"));
            let (title, sub, again) = match &w.test {
                Test::Rest => (tr("Not tried yet").to_string(), String::new(), true),
                Test::Running => (tr("Connecting…").into(), tr("A model on this PC may have to load first").into(), false),
                Test::Good(s) => (tr("It works").into(), s.clone(), true),
                Test::Bad(s) => (tr("That did not work").into(), s.clone(), true),
            };
            l.button(&title, &sub, if again { tr("Try again") } else { "…" }, if again { Act::ModelTest } else { Act::None });
            l.section(tr("Model"));
            let hint = if e.provider == Provider::Codex { tr("Empty: the one Codex uses") } else { tr("Name of the model") };
            l.wide_field(if e.provider == Provider::Azure { tr("Name of your deployment") } else { tr("Model") }, Field::Model, hint);
            let typed = st.draft(Field::Model).trim().to_lowercase();
            // Once one is chosen the others are still there to compare.
            let exact = w.models.iter().any(|m| m.to_lowercase() == typed);
            for m in w.models.iter().filter(|m| exact || m.to_lowercase().contains(&typed)).take(40) {
                let on = m.to_lowercase() == typed;
                if let Some(r) = l.block(38.0) {
                    let c = l.ui.c;
                    let r = r.inset(0.0, 2.0);
                    l.ui.p.fill(r, 11.0, if on { c.raised } else { c.card });
                    l.ui.text(m, rect(r.x + 14.0, r.y, r.w - 50.0, r.h), 13.0, if on { 600 } else { 400 }, c.text);
                    if on {
                        l.ui.p.icon(g::CHECK, rect(r.right() - 34.0, r.y, 20.0, r.h), 13.0, c.accent);
                    }
                    l.ui.spot(r, m, 11.0, Act::ModelPick(m.clone())).role = Role::Radio(on);
                }
            }
            if !typed.is_empty() || e.provider == Provider::Codex {
                l.button(tr("Ask it a question"), tr("One short answer shows that the model itself works"), tr("Try the model"), if w.test == Test::Running { Act::None } else { Act::ModelTry });
            }
        }
        2 => {
            l.section(tr("Name"));
            l.wide_field(tr("What to call it here"), Field::ModelName, e.provider.name());
        }
        _ => {
            l.section(tr("Ready to save"));
            let key = if e.provider.key() == Key::Never {
                tr("Not needed")
            } else if !st.draft(Field::ModelKey).trim().is_empty() {
                tr("Goes to the Credential Manager of Windows")
            } else if w.keeps_key() {
                tr("Stays as it is saved")
            } else {
                tr("None")
            };
            let model = if e.model.is_empty() { tr("The one Codex uses") } else { &e.model };
            for (k, v) in [(tr("Name"), e.name.as_str()), (tr("Endpoint type"), e.provider.name()), (tr("Base URL"), e.url.as_str()), (tr("Model"), model), (tr("API key"), key)] {
                if v.is_empty() {
                    continue;
                }
                if let Some(q) = l.row(k, "", 400.0) {
                    l.ui.right(v, rect(q.right() - 400.0, q.y, 400.0, q.h), 13.0, 600, l.ui.c.text);
                }
            }
            if !llm::at_home(e) {
                l.note(tr("What you ask this model leaves your PC and goes to that service. It may cost money there."));
            }
        }
    }
    if let Some(p) = &w.problem {
        l.note(p);
    }
    l.a.cut_top(8.0);
    if let Some(mut r) = l.block(40.0) {
        let last = w.step + 1 == STEPS;
        let label = if last { tr("Save") } else { tr("Continue") };
        l.ui.button(r.cut_right(130.0), None, label, Kind::Primary, if last { Act::ModelSave } else { Act::ModelStep(1) });
        r.cut_right(8.0);
        if w.step > 0 {
            l.ui.button(r.cut_right(100.0), None, tr("Back"), Kind::Normal, Act::ModelStep(-1));
        }
        l.ui.button(r.cut_left(110.0), None, tr("Cancel"), Kind::Normal, Act::ModelCancel);
    }
}
