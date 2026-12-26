//! What the user makes: pills, modes and themes.
use crate::app::{App, Tick};
use crate::jobs;
use crate::state::*;
use crate::views::topic;
use smooth_core::config::{Config, Island, Own};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::{own, theme};
use smooth_platform::vault;
use std::time::{Duration, Instant};

/// The fields of a pill of one's own.
pub const FIELDS: [Field; 5] = [Field::OwnName, Field::OwnFrom, Field::OwnPath, Field::OwnUnit, Field::OwnKey];

pub fn vault_id(id: u8) -> String {
    format!("own-{id}")
}
/// Where the script goes that a model wrote for a pill.
fn script_file(id: u8) -> std::path::PathBuf {
    crate::app::file("pills").join(format!("pill-{id}.ps1"))
}
/// Protocol, name and port: whoever answers there is the same as before.
fn door(from: &str) -> String {
    let (kind, rest) = from.split_once("://").unwrap_or(("", from));
    format!("{kind}://{}", rest.split(['/', '?']).next().unwrap_or("")).to_lowercase()
}
/// A saved key only goes back to where it was meant for.
pub fn keeps_key(m: &Making) -> bool {
    m.saved.as_ref().is_some_and(|s| !own::script(s) && door(&s.from) == door(&m.own.from))
}

impl App {
    // Pills.

    pub fn own_begin(&mut self, o: Own, saved: bool) {
        self.set_field(None);
        for (f, t) in FIELDS.into_iter().zip([&o.name, &o.from, &o.field, &o.unit, ""]) {
            self.st.drafts.insert(f, TextBox::new(t));
        }
        self.st.making = Some(Making { saved: saved.then(|| o.clone()), own: o, test: Test::Rest, run: 0, problem: None, script: None, note: String::new() });
        self.dirty |= topic::VIEW;
    }
    /// Let the model make one from a few words.
    pub fn own_wish(&mut self) {
        let words = self.st.draft(Field::OwnWish).trim().to_string();
        self.dirty |= topic::VIEW;
        let Some(e) = self.st.cfg.models.chosen().cloned().filter(|_| self.st.wishing.waits.is_none()) else { return };
        if words.is_empty() {
            self.st.wishing.said = Some(tr("Say first what it should show, in the field “What should it show?”").into());
            self.set_field(Some(Field::OwnWish));
            return;
        }
        self.set_field(None);
        self.runs += 1;
        self.st.wishing = Wishing { waits: Some(self.runs), said: None };
        jobs::make_pill(&self.link, self.runs, e, words);
    }
    pub fn own_came(&mut self, run: u64, r: Result<(own::Made, Option<Result<String, String>>), String>) {
        if self.st.wishing.waits != Some(run) {
            return;
        }
        self.st.wishing = Wishing::default();
        self.dirty |= topic::VIEW;
        let good = r.is_ok();
        match r {
            Err(e) => self.st.wishing.said = Some(e),
            Ok(_) if self.st.making.is_some() => self.st.wishing.said = Some(tr("The model was done while you made another pill. Ask it again").into()),
            Ok((m, tried)) => {
                self.own_begin(Own { id: self.st.cfg.free_own(), ..m.own }, false);
                if let Some(x) = &mut self.st.making {
                    (x.script, x.note) = (m.script, m.note);
                    x.test = tried.map_or(Test::Rest, |t| t.map_or_else(Test::Bad, Test::Good));
                }
            }
        }
        // Whoever went on with something else in the meantime hears of it.
        if self.shown.window(Desk::Settings).map(|w| &w.what) != Some(&What::Settings(Page::Own)) {
            self.say(if good { tr("Your pill is ready") } else { tr("The pill did not work out") }, tr("Click to see it"));
            if let Some(t) = &mut self.st.toast {
                t.to = To::Own;
            }
        }
    }
    /// The user has seen the script and wants it: now it becomes a file.
    fn own_write(&mut self) {
        let Some(m) = &mut self.st.making else { return };
        let Some(text) = &m.script else { return };
        let path = script_file(m.own.id);
        // Windows PowerShell takes a file without this mark for one in an old code page.
        match smooth_core::store::write_atomic(&path, format!("\u{feff}{text}").as_bytes()) {
            Ok(()) => m.own.from = path.to_string_lossy().into_owned(),
            Err(e) => m.problem = Some(e.to_string()),
        }
    }
    pub fn own_end(&mut self) {
        if let Some(m) = self.st.making.take() {
            if m.script.is_some() && !self.st.cfg.own.iter().any(|o| o.id == m.own.id) {
                let _ = std::fs::remove_file(script_file(m.own.id));
            }
            if self.st.field.is_some_and(|f| FIELDS.contains(&f)) {
                self.set_field(None);
            }
            self.st.drafts.remove(&Field::OwnKey);
        }
        self.dirty |= topic::VIEW;
    }
    /// Take what the fields say. `false` if it cannot work.
    fn own_read(&mut self) -> bool {
        self.set_field(None);
        let text = |f| self.st.draft(f).trim().to_string();
        // Explorer copies paths in quotes.
        let (name, from, field, unit) = (text(Field::OwnName), text(Field::OwnFrom).trim_matches('"').to_string(), text(Field::OwnPath), text(Field::OwnUnit));
        let key = self.st.draft(Field::OwnKey).trim().to_string();
        self.dirty |= topic::VIEW | topic::EDIT;
        let Some(m) = &mut self.st.making else { return false };
        (m.own.name, m.own.from, m.own.field, m.own.unit) = (name, from, field, unit);
        m.problem = None;
        if m.script.is_some() {
            self.own_write();
            return self.st.making.as_ref().is_some_and(|m| m.problem.is_none());
        }
        m.problem = if m.own.from.is_empty() {
            Some(tr("Where does the value come from?").into())
        } else if own::script(&m.own) {
            (!std::path::Path::new(&m.own.from).is_file()).then(|| tr("There is no such file").into())
        } else {
            own::request(&m.own, &key).err().map(|e| jobs::wrong(e).into())
        };
        m.problem.is_none()
    }
    pub fn own_try(&mut self) {
        if !self.own_read() {
            return;
        }
        let typed = self.st.draft(Field::OwnKey).trim().to_string();
        let Some(m) = &mut self.st.making else { return };
        m.run += 1;
        m.test = Test::Running;
        let key = if typed.is_empty() && keeps_key(m) { None } else { Some(typed) };
        jobs::own(&self.link, m.own.clone(), key, Some(m.run));
    }
    pub fn own_save(&mut self) {
        if !self.own_read() {
            return;
        }
        let typed = self.st.draft(Field::OwnKey).trim().to_string();
        let Some(m) = &mut self.st.making else { return };
        if m.own.name.is_empty() {
            m.own.name = tr("My pill").into();
        }
        let id = vault_id(m.own.id);
        if own::script(&m.own) || typed.is_empty() && !keeps_key(m) {
            vault::forget(&id);
        } else if !typed.is_empty() && vault::put(&id, &typed).is_err() {
            m.problem = Some(tr("Windows did not keep the key").into());
            return;
        }
        let (o, new) = (m.own.clone(), m.saved.is_none());
        // From here on the file belongs to the pill.
        m.script = None;
        self.own_end();
        self.st.readings.remove(&o.id);
        self.asked.remove(&o.id);
        self.cancel(Tick::Own(o.id));
        self.set(|c| {
            match c.own.iter_mut().find(|x| x.id == o.id) {
                Some(x) => *x = o.clone(),
                None => c.own.push(o.clone()),
            }
            if new {
                c.bar.show(Island::Own(o.id));
            }
        });
    }
    pub fn own_remove(&mut self, id: u8) {
        vault::forget(&vault_id(id));
        self.st.readings.remove(&id);
        let _ = std::fs::remove_file(script_file(id));
        self.set(|c| {
            c.own.retain(|o| o.id != id);
            let i = Island::Own(id);
            for b in std::iter::once(&mut c.bar).chain(c.modes.list.iter_mut().map(|m| &mut m.bar)) {
                b.skins.remove(&i.id());
                b.aligned.retain(|x| *x != i);
                b.keep(i, Default::default());
            }
        });
    }
    /// Ask now, unless an answer is still on its way.
    pub fn own_ask(&mut self, id: u8) {
        let Some(o) = self.st.cfg.own.iter().find(|o| o.id == id).cloned() else { return };
        let r = self.st.readings.entry(id).or_default();
        self.asked.insert(id, Instant::now());
        if !std::mem::replace(&mut r.waits, true) {
            jobs::own(&self.link, o, None, None);
        }
    }
    /// Ask again when it is time, but only those that can be seen.
    pub fn own_demand(&mut self, bar: bool, open: Option<Island>) {
        let ids: Vec<(u8, u32)> = self.st.cfg.own.iter().map(|o| (o.id, o.seconds)).collect();
        for (id, seconds) in ids {
            let i = Island::Own(id);
            let seen = open == Some(i) || bar && self.st.cfg.bar.order.contains(&i);
            let t = Tick::Own(id);
            if !seen {
                self.cancel(t);
            } else if !self.waiting(t) {
                let rest = self.asked.get(&id).map_or(Duration::ZERO, |a| Duration::from_secs(seconds as u64).saturating_sub(a.elapsed()));
                self.after(t, rest.as_millis() as u64);
            }
        }
    }
    pub fn own_said(&mut self, id: u8, r: Result<String, String>) {
        if !self.st.cfg.own.iter().any(|o| o.id == id) {
            return;
        }
        let now = self.st.now;
        let x = self.st.readings.entry(id).or_default();
        x.waits = false;
        match r {
            Ok(v) => (x.value, x.trouble, x.at) = (Some(v), None, now),
            Err(e) => x.trouble = Some(e),
        }
        self.dirty |= topic::OWN;
    }

    // Modes.

    pub fn mode(&mut self, change: impl FnOnce(&mut Config)) {
        // Its folder may not be on the other bar.
        if matches!(self.panel(), Some(What::Folder(_))) {
            self.close(true);
        }
        self.set(change);
        self.fill_folders();
    }
    pub fn modes_set_up(&mut self) {
        self.set(|c| {
            for n in [tr("Work"), tr("Gaming"), tr("Stream")] {
                c.add_mode(n);
            }
            c.modes.game = tr("Gaming").into();
        });
    }

    // Themes.

    pub fn wear(&mut self, text: &str) {
        let Some(new) = theme::read(text, &self.st.cfg) else {
            self.st.themes = Themes { said: Some(tr("There is no theme in it").into()), ..std::mem::take(&mut self.st.themes) };
            self.dirty |= topic::VIEW;
            return;
        };
        let was = self.st.cfg.clone();
        self.set(|c| *c = new);
        self.fresh_fields();
        self.st.themes = Themes { before: Some(Box::new(was)), said: Some(tr("This is it. “Undo” brings the old look back").into()), waits: false };
        self.dirty |= topic::VIEW;
    }
    pub fn undress(&mut self) {
        if let Some(was) = self.st.themes.before.take() {
            self.set(|c| theme::copy(&was, c));
            self.fresh_fields();
        }
        self.st.themes.said = None;
        self.dirty |= topic::VIEW;
    }
    /// The field would otherwise write the old typeface back.
    fn fresh_fields(&mut self) {
        let t = TextBox::new(&self.st.cfg.look.font);
        self.st.drafts.insert(Field::Font, t);
    }
    pub fn wish(&mut self) {
        let words = self.st.draft(Field::Wish).trim().to_string();
        self.dirty |= topic::VIEW;
        let Some(e) = self.st.cfg.models.chosen().cloned().filter(|_| !self.st.themes.waits) else { return };
        if words.is_empty() {
            self.st.themes.said = Some(tr("Say first how it should look, in the field “Describe one”").into());
            self.set_field(Some(Field::Wish));
            return;
        }
        self.set_field(None);
        self.st.themes.waits = true;
        self.st.themes.said = None;
        self.dirty |= topic::VIEW;
        jobs::wish(&self.link, e, words);
    }
    pub fn theme_came(&mut self, r: Result<String, String>) {
        self.st.themes.waits = false;
        match r {
            Ok(t) if theme::read(&t, &self.st.cfg).is_none() => {
                let said: String = t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(160).collect();
                self.st.themes.said = Some(format!("{} “{said}…”", tr("The model did not answer with a theme. Try again, or another model. It said:")));
            }
            Ok(t) => self.wear(&t),
            Err(e) => self.st.themes.said = Some(format!("{} {e}", tr("The model could not be asked:"))),
        }
        self.dirty |= topic::VIEW;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_saved_key_stays_with_its_server() {
        let own = |from: &str| Own { from: from.into(), ..Default::default() };
        let m = |was: &str, now: &str| Making { own: own(now), saved: Some(own(was)), test: Test::Rest, run: 0, problem: None, script: None, note: String::new() };
        assert!(keeps_key(&m("http://ha.local:8123/api/states/a", "http://HA.local:8123/api/states/b?x")));
        assert!(!keeps_key(&m("http://ha.local:8123/a", "http://ha.local:81/a")));
        assert!(!keeps_key(&m("https://a.com/x", "https://b.com/x")));
        assert!(!keeps_key(&m("https://a.com?x", "http://a.com?x")));
        assert!(!keeps_key(&m("C:\\a.ps1", "C:\\a.ps1")));
    }
}
