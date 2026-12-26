//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::Slot;
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::areas::purpose_name;
use crate::views::topic;
use smooth_core::config::{Endpoint, Island, Own, Provider, Purpose, PILLS};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::stash::StashKind;
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::{kinds, llm};
use smooth_core::{quickadd, Rect};
use smooth_platform::{apps, audio, clipboard, media, net, notify, power, taskbar, tray, util, wallpaper, wins};
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

impl App {
    pub fn act(&mut self, a: Act, at: At) {
        // A menu is gone once something was chosen from it.
        if at.slot == Slot::Menu {
            self.close_menu();
        }
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Open(What::Menu(m)) => {
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if matches!(at.slot, Slot::Bar(_)) {
                    self.close(false);
                }
                self.open_menu(What::Menu(m), at.monitor, at.x, at.y)
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = matches!(w, What::Widget(Island::Apps | Island::Tray) | What::Calendar | What::Ask).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::Close if self.on_desk && at.slot == Slot::Sheet => self.close_window(),
            Act::Close => self.close(true),

            Act::App(id) => self.app(&id),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Admin(id) => self.launch(id, true),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id);
                }
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartPin(id, on) => {
                let mut v = crate::views::start::pinned(&self.st);
                v.retain(|p| *p != id);
                if on {
                    v.push(id);
                }
                self.set(|c| c.bar.start_pins = Some(v));
            }
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => self.set(|c| c.bar.hidden_apps.push(id)),
            Act::NewFolder(app) => {
                let mut n = 0;
                self.set(|c| {
                    n = c.bar.add_folder(tr("Folder"));
                    if let Some(a) = app {
                        c.bar.file(n, &a, true);
                    }
                });
                self.open(What::Folder(n), Some(at.monitor), None);
                self.set_field(Some(Field::Folder));
                // Typing replaces the name it got.
                self.st.drafts.entry(Field::Folder).or_default().select_all();
            }
            Act::DropFolder(n) => {
                self.close_menu();
                if matches!(self.panel(), Some(What::Folder(_))) {
                    self.close(true);
                }
                self.set_field(None);
                self.st.unfolded.retain(|k| !k.starts_with("folder:"));
                self.set(|c| {
                    if n < c.bar.folders.len() {
                        c.bar.folders.remove(n);
                    }
                });
            }
            Act::AddApps(Some(n)) => {
                self.close_menu();
                if self.panel() != Some(&What::Folder(n)) {
                    self.open(What::Folder(n), Some(at.monitor), None);
                }
                self.st.adding = true;
                self.st.drafts.insert(Field::AddApps, TextBox::default());
                self.set_field(Some(Field::AddApps));
                self.refresh_apps();
                self.dirty |= topic::VIEW;
            }
            Act::AddApps(None) => {
                self.set_field(None);
                self.st.adding = false;
                self.dirty |= topic::VIEW;
            }
            Act::Purpose(n, p) => {
                self.set_field(None);
                self.st.asked = None;
                self.set(|c| {
                    let Some(f) = c.bar.folders.get_mut(n) else { return };
                    // A name and a picture nobody chose follow the purpose.
                    let old = f.kind;
                    let given = f.name.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ') == tr("Folder") || f.name == purpose_name(old);
                    if given && !matches!(p, Purpose::Own | Purpose::Words) {
                        f.name = purpose_name(p).into();
                    }
                    if f.icon.is_empty() || f.icon == old.glyph() {
                        f.icon = if p == Purpose::Own { String::new() } else { p.glyph().into() };
                    }
                    f.turn(p);
                });
                self.fill_folders();
            }
            Act::AskFolder(n) => {
                self.set_field(None);
                let (Some(f), Some(e)) = (self.st.cfg.bar.folders.get(n), self.st.cfg.models.chosen()) else { return };
                if f.words.trim().is_empty() {
                    self.st.asked = Some((n, tr("Write what the folder is for first").into()));
                } else {
                    let apps = self.st.apps.iter().map(|a| (a.id.clone(), a.name.clone())).collect();
                    jobs::sort_out(&self.link, n, f.words.clone(), e.clone(), apps);
                    self.st.asking = Some(n);
                }
                self.dirty |= topic::VIEW;
            }
            Act::Fold(key) => {
                self.set_field(None);
                let open = self.st.unfolded.contains(&key);
                self.unfold(&key);
                if open {
                    self.st.unfolded.remove(&key);
                }
                self.st.wheel = None;
                self.dirty |= topic::VIEW;
            }
            Act::Area(key) => {
                self.unfold(&key);
                self.open(What::Settings(Page::Areas), Some(at.monitor), None);
            }
            Act::OwnNew(from) => {
                let id = self.st.cfg.free_own();
                self.own_begin(Own { id, from, ..Default::default() }, false);
            }
            Act::OwnScript => jobs::choose_script(&self.link),
            Act::OwnWish => self.own_wish(),
            Act::OwnEdit(id) => {
                if let Some(o) = self.st.cfg.own.iter().find(|o| o.id == id).cloned() {
                    self.act(Act::Open(What::Settings(Page::Own)), at);
                    self.own_begin(o, true);
                }
            }
            Act::OwnRemove(id) => self.own_remove(id),
            Act::OwnEvery(s) => {
                if let Some(m) = &mut self.st.making {
                    m.own.seconds = s;
                }
                self.dirty |= topic::VIEW;
            }
            Act::OwnTry => self.own_try(),
            Act::OwnSave => self.own_save(),
            Act::OwnCancel => self.own_end(),
            Act::OwnAsk(id) => self.own_ask(id),
            Act::Enter(m) => {
                self.close_menu();
                self.mode(|c| c.enter(&m));
            }
            Act::ModesSetUp => self.modes_set_up(),
            Act::ThemeSave => jobs::save_theme(&self.link, smooth_core::theme::write(&self.st.cfg)),
            Act::ThemeOpen => jobs::open_theme(&self.link),
            Act::ThemeWish => self.wish(),
            Act::ThemeUndo => self.undress(),
            Act::StopModel(id) => {
                if let Some(e) = self.local_server() {
                    self.st.stopping = Some(id.clone());
                    jobs::stop_model(&self.link, e, id);
                    self.dirty |= topic::LOCAL;
                }
            }
            Act::ModelNew => {
                let id = self.st.cfg.models.free_id();
                self.wizard(Endpoint { id, provider: Provider::Unsloth, ..Default::default() }, None);
            }
            Act::ModelEdit(id) => {
                if let Some(e) = self.st.cfg.models.list.iter().find(|e| e.id == id).cloned() {
                    self.wizard(e.clone(), Some(e));
                }
            }
            Act::ModelRemove(id) => {
                smooth_platform::vault::forget(&id);
                self.set(|c| c.models.list.retain(|e| e.id != id));
            }
            Act::ModelType(p) => {
                self.set_field(None);
                if let Some(w) = self.st.wizard.as_mut().filter(|w| w.e.provider != p) {
                    w.e.provider = p;
                    w.problem = None;
                    let url = if p.own_url() { "" } else { p.url() };
                    self.st.drafts.insert(Field::ModelUrl, TextBox::new(url));
                    self.st.drafts.insert(Field::Model, TextBox::default());
                    // A key for one service is nobody else's business.
                    self.st.drafts.insert(Field::ModelKey, TextBox::default());
                }
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::ModelStep(by) => self.wizard_step(by),
            Act::ModelTest => self.wizard_test(false),
            Act::ModelTry => self.wizard_test(true),
            Act::ModelPick(m) => {
                self.st.drafts.insert(Field::Model, TextBox::new(&m));
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::ModelSave => self.wizard_save(),
            Act::ModelCancel => {
                self.end_wizard();
                self.dirty |= topic::VIEW;
            }
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id) {
                    self.shut(h);
                }
            }
            Act::EndTask(id) => {
                let mut pids: Vec<u32> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.say(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) => {
                if !wins::end_task(pid) {
                    self.say(tr("Windows did not allow it"), "");
                }
            }
            Act::Window(h) => {
                self.close(false);
                self.go_to(h);
            }
            Act::CloseWindow(h) => {
                self.shut(h);
                self.after(Tick::Windows, 200);
            }

            Act::Media(c) => {
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(s, false),
            Act::Focus => self.timer(self.st.cfg.home.focus_minutes * 60, true),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    match t.paused.take() {
                        Some(left) => t.ends = Instant::now() + left,
                        None => t.paused = Some(t.left()),
                    }
                }
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }
            Act::TimerStop => {
                self.st.timer = None;
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }

            Act::Tab(t) => {
                self.set_field(None);
                self.st.tab = t;
                self.dirty |= topic::VIEW;
            }
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::TodoDone(i) => {
                if let Some(t) = self.st.todos.get_mut(i) {
                    t.done ^= true;
                }
                self.todos_changed();
            }
            Act::TodoDelete(i) => {
                if i < self.st.todos.len() {
                    self.st.todos.remove(i);
                }
                self.todos_changed();
            }
            Act::Agent(id) => {
                if self.st.toast.as_ref().is_some_and(|t| t.to == To::Thread(id.clone())) {
                    self.st.toast = None;
                    self.dirty |= topic::NOTES;
                }
                if let Some(link) = smooth_platform::agents::root().and_then(|r| smooth_platform::agents::link(&r, &id)) {
                    self.act(Act::Url(link), at);
                }
            }
            Act::NoteOpen(id) => {
                let note = self.st.notes.iter().find(|n| n.id == id).or(self.st.toast.as_ref().map(|t| &t.note)).cloned();
                self.dismiss(id);
                match note {
                    Some(notify::Note { link: Some(l), .. }) => self.act(Act::Url(l), at),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
            }
            Act::NoteDismiss(id) => self.dismiss(id),
            Act::NotesClear => {
                let _ = self.to.notes.send(notify::Cmd::Clear);
                self.st.notes.clear();
                self.st.toast = None;
                self.dirty |= topic::NOTES;
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                self.st.day = d;
                self.dirty |= topic::VIEW;
            }
            Act::Month => {
                self.st.month ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.act(h.act, at);
                }
            }

            Act::Session(s) => {
                self.close(false);
                self.save();
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                self.st.net.wifi = Some(on);
                let _ = self.to.net.send(net::Cmd::WifiPower(on));
                self.dirty |= topic::NET;
            }
            Act::Bluetooth(on) => {
                self.st.net.bluetooth = Some(on);
                let _ = self.to.net.send(net::Cmd::BluetoothPower(on));
                self.dirty |= topic::NET;
            }
            Act::Connect(ssid, ask) => {
                if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.st.wifi_ask = None;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Disconnect => {
                let _ = self.to.net.send(net::Cmd::Disconnect);
            }
            Act::Output(id) => {
                self.st.sound.device.clone_from(&id);
                let _ = self.to.audio.send(audio::Cmd::Device(id));
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                self.st.sound.muted ^= true;
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.dirty |= topic::SOUND;
            }
            Act::MuteApp(exe, on) => {
                for s in self.st.sound.sessions.iter_mut().filter(|s| s.exe == exe) {
                    s.muted = on;
                }
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
                self.dirty |= topic::SOUND;
            }
            Act::Mode(m) => {
                power::set_mode(m);
                self.st.mode = power::mode();
                self.dirty |= topic::POWER;
            }
            Act::Plan(id) => {
                power::set_plan(id);
                self.st.plans = power::plans();
                self.st.mode = power::mode();
                self.dirty |= topic::POWER;
            }

            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),

            Act::Wallpaper(p) => util::thread("set wallpaper", move || {
                wallpaper::set(&p);
            }),
            Act::GoogleFile => jobs::google_file(&self.link),
            Act::GoogleIn => self.google_in(),
            Act::Ask(a) => self.ask(a, at),
            Act::AskNew => self.forget_talk(),
            Act::Chat(id) => self.open_chat(id),
            Act::ChatForget(id) => self.forget_chat(id),
            Act::ChatsForget => self.forget_chats(),
            Act::ChatsFrom(n) => {
                self.st.chats_from = n;
                self.dirty |= topic::ASK;
            }
            Act::AskCopy => self.copy_answer(),
            Act::Do(v) => self.carry_out(&v),
            Act::GoogleOut => {
                jobs::google_out();
                self.st.google = SignIn::Rest;
                self.set(|c| c.feeds.google = false);
            }
            Act::ScreenDay(d) => {
                self.st.screen_day = d.clamp(-59, 0);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let shot = u.starts_with("ms-screenclip:");
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    util::open(&u);
                });
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                util::thread("open", move || util::reveal(&p));
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    self.close(true);
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Set(f) => {
                self.st.wheel = None;
                self.set(|c| f(c));
                self.dirty |= topic::VIEW;
            }
            Act::Wheel(key, now, to) => {
                self.set_field(None);
                self.st.wheel = match self.st.wheel.take() {
                    Some(w) if w.key == key => None,
                    _ => {
                        self.st.drafts.insert(Field::Hex, TextBox::new(&now.hex()));
                        Some(Wheel { key, hsl: now.hsl(), to })
                    }
                };
                self.dirty |= topic::VIEW;
            }
            Act::Autostart(on) => {
                if let Err(e) = crate::install::set_autostart(on) {
                    self.say(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            Act::ClaudeSetup => {
                match crate::install::claude_setup() {
                    Ok(()) => self.say("Claude Code", tr("Connected. The limits appear after its next answer.")),
                    Err(e) => self.say(tr("That did not work"), &e),
                }
                self.st.claude_ready = crate::install::claude_ready();
                self.dirty |= topic::VIEW | topic::LIMITS;
            }
            Act::StartFold(key) => {
                if !self.st.start_open.remove(&key) {
                    self.st.start_open.insert(key);
                }
                self.dirty |= topic::APPS;
            }
            Act::StartShow(id, on) => self.set(|c| {
                c.search.hidden.retain(|x| *x != id);
                c.search.shown.retain(|x| *x != id);
                if on { &mut c.search.shown } else { &mut c.search.hidden }.push(id);
            }),
            Act::StartSort => {
                let Some(e) = self.st.cfg.models.chosen().cloned().filter(|_| !self.st.start_sorting) else { return };
                // What the rules or the user have decided already is not asked about.
                let open = |a: &&smooth_platform::apps::App| !a.rare && !self.st.cfg.search.shown.contains(&a.id);
                let apps = self.st.apps.iter().filter(open).map(|a| (a.id.clone(), a.name.clone())).collect();
                (self.st.start_sorting, self.st.start_said) = (true, None);
                jobs::rare(&self.link, e, apps);
                self.dirty |= topic::VIEW;
            }
            Act::LogIn(s) => {
                self.st.getting.insert(s.package(), None);
                jobs::log_in(&self.link, s);
                self.dirty |= topic::VIEW;
            }
            Act::Install(p) => {
                self.st.getting.insert(p, None);
                jobs::install(&self.link, p);
                self.dirty |= topic::VIEW;
            }
            Act::LookForUpdate => self.look_for_update(),
            Act::Update => {
                if let (Some(r), false) = (self.st.update.newer().cloned(), self.st.update.busy()) {
                    self.st.update.stage = Stage::Fetching(0.0);
                    self.dirty |= topic::UPDATE;
                    crate::update::fetch(&self.link, r, self.run.trial);
                }
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::Quit => self.quit(),
            Act::RestartExplorer => util::thread("explorer", || {
                let mut pids: Vec<u32> = taskbar::explorer_bars().into_iter().map(wins::pid).collect();
                pids.dedup();
                for p in pids {
                    wins::end(p);
                }
                // Windows usually starts it again by itself.
                std::thread::sleep(Duration::from_secs(3));
                if taskbar::explorer_bars().is_empty() {
                    util::run("explorer.exe", "", false);
                }
            }),
        }
    }

    fn windows_of(&self, id: &str) -> Vec<isize> {
        self.st.tasks.iter().find(|t| t.id == id).map(|t| t.windows.clone()).unwrap_or_default()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    fn app(&mut self, id: &str) {
        let w = self.windows_of(id);
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| self.st.wins.iter().any(|x| x.hwnd == w[i] && x.minimized));
        let Some(first) = w.first().copied() else {
            return self.launch(id.to_string(), false);
        };
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                if id == SETTINGS {
                    self.stow();
                } else {
                    wins::minimize(w[i]);
                }
            }
            Some(_) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                // The one at the very back comes next, so clicking again goes through all of them.
                self.go_to(*w.last().unwrap());
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                self.go_to(first);
            }
        }
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    fn show(&mut self, id: &str) {
        let Some(w) = smooth_core::tasks::to_show(&self.windows_of(id), self.st.active) else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(id, Poke::Hop(STEP));
        self.go_to(w);
    }
    fn launch(&mut self, id: String, admin: bool) {
        if id == SETTINGS {
            return self.open(What::Settings(Page::General), None, None);
        }
        self.expect();
        self.close(false);
        self.starts(&id);
        util::thread("launch", move || {
            apps::launch(&id, admin);
        });
    }
    fn timer(&mut self, secs: i64, focus: bool) {
        self.st.timer = Some(Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus });
        self.cancel(Tick::Second);
        self.dirty |= topic::TIMER;
        if self.panel() == Some(&What::Start) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        if id != 0 {
            let _ = self.to.notes.send(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            let x = screen.m.x + (at.x * screen.scale).round() as i32;
            let y = screen.m.y + (at.y * screen.scale).round() as i32;
            if c == tray::Click::Right && matches!(self.panel(), Some(What::Quick(Quick::Main) | What::Widget(Island::Tray))) {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y);
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Enter in a field, or the button next to it.
    fn google_in(&mut self) {
        let id = self.st.draft(Field::GoogleId).trim().to_string();
        let secret = self.st.draft(Field::GoogleSecret).trim().to_string();
        self.st.google = if smooth_core::google::is_id(&id) {
            self.set(|c| c.feeds.google_id.clone_from(&id));
            jobs::google_in(&self.link, id, secret);
            SignIn::Waiting
        } else if id.is_empty() {
            SignIn::Failed(tr("First step 4: choose the file, or type the client ID").into())
        } else {
            SignIn::Failed(tr("The client ID ends in .apps.googleusercontent.com").into())
        };
        self.dirty |= topic::VIEW;
    }
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::Search | Field::Filter | Field::Clips => {}
            // From the panel of the pill it goes on in a conversation of its own.
            Field::Ask if self.panel() == Some(&What::Home) => {
                if !text.is_empty() {
                    self.ask(About::Question(text), self.keyboard());
                }
            }
            Field::Ask => {
                if !text.is_empty() && self.go_on(&text) {
                    clear(self);
                }
            }
            Field::Todo | Field::Agenda => {
                let today = self.st.today();
                let Some(e) = quickadd::parse(&text, today) else { return };
                // On another day's page a day has to be named only to mean a different one.
                let day = if f == Field::Agenda && e.day == today { self.st.day } else { e.day };
                match (f, e.minutes) {
                    (Field::Todo, None) => {
                        self.st.todos.push(Todo { text: e.title, done: false, day });
                        self.todos_changed();
                    }
                    (_, m) => {
                        self.st.own.push(OwnEvent { title: e.title, start: day.at(m.unwrap_or(0)) });
                        self.events_changed();
                        if f == Field::Todo {
                            self.st.day = day;
                        }
                    }
                }
                clear(self);
            }
            Field::Timer => {
                if let Some(s) = quickadd::duration(&text) {
                    clear(self);
                    self.set_field(None);
                    self.timer(s, false);
                }
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take() {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                let url = text.replacen("webcal://", "https://", 1);
                if url.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if url.starts_with("https://") {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&url) {
                            c.feeds.calendars.push(url)
                        }
                    });
                }
            }
            Field::Limits => {
                // Explorer copies paths in quotes.
                let from = text.trim().trim_matches('"').to_string();
                if from.starts_with("http://") {
                    self.say(tr("Only addresses that start with https:// work"), "");
                } else if from.starts_with("https://") || std::path::Path::new(&from).is_file() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.ai.sources.contains(&from) {
                            c.ai.sources.push(from)
                        }
                    });
                } else if !from.is_empty() {
                    self.say(tr("There is no such file"), &from);
                }
            }
            Field::Hex | Field::Name | Field::Font | Field::Github | Field::Folder => self.set_field(None),
            Field::Words => self.act(Act::AskFolder(self.st.wording), self.keyboard()),
            Field::AddApps => {}
            Field::OwnName | Field::OwnFrom | Field::OwnPath | Field::OwnUnit | Field::OwnKey => self.own_try(),
            Field::Mode => {
                clear(self);
                self.set(|c| c.add_mode(&text));
            }
            Field::Wish => self.wish(),
            Field::OwnWish => self.own_wish(),
            Field::GoogleId | Field::GoogleSecret => self.google_in(),
            Field::ModelUrl | Field::ModelKey | Field::Model | Field::ModelName => self.wizard_step(1),
        }
    }
    /// Open a part of the settings, with what it lies in. All others close.
    fn unfold(&mut self, key: &str) {
        self.st.unfolded = unfolded(key);
        if let Some(n) = key.strip_prefix("folder:").and_then(|n| n.parse::<usize>().ok()) {
            let words = self.st.cfg.bar.folders.get(n).map_or("", |f| f.words.as_str());
            self.st.drafts.insert(Field::Words, TextBox::new(words));
            self.st.wording = n;
            self.st.asked = None;
        }
    }

    fn wizard(&mut self, e: Endpoint, saved: Option<Endpoint>) {
        self.set_field(None);
        let url = if e.url.is_empty() { e.provider.url() } else { &e.url };
        for (f, t) in [(Field::ModelUrl, url), (Field::ModelKey, ""), (Field::Model, &e.model), (Field::ModelName, &e.name)] {
            self.st.drafts.insert(f, TextBox::new(t));
        }
        self.st.wizard = Some(Wizard { step: 0, e, saved, models: vec![], test: Test::Rest, run: 0, problem: None });
        self.dirty |= topic::VIEW;
    }
    /// The panel closes, perhaps only to fetch the key: the rest is kept, a typed key is not.
    pub fn leave_wizard(&mut self) {
        self.st.drafts.remove(&Field::OwnKey);
        let typed = self.st.drafts.remove(&Field::ModelKey).is_some_and(|t| !t.is_empty());
        if let Some(w) = self.st.wizard.as_mut().filter(|_| typed) {
            w.step = 0;
        }
    }
    fn end_wizard(&mut self) {
        if self.st.wizard.take().is_some() {
            if matches!(self.st.field, Some(Field::ModelUrl | Field::ModelKey | Field::Model | Field::ModelName)) {
                self.set_field(None);
            }
            self.st.drafts.remove(&Field::ModelKey);
        }
    }
    fn wizard_step(&mut self, by: i8) {
        self.set_field(None);
        let text = |f| self.st.draft(f).trim().to_string();
        let (url, key, model, name) = (text(Field::ModelUrl), text(Field::ModelKey), text(Field::Model), text(Field::ModelName));
        let Some(w) = &mut self.st.wizard else { return };
        self.dirty |= topic::VIEW | topic::EDIT;
        w.problem = None;
        if by < 0 {
            w.step = w.step.saturating_sub(1);
            return;
        }
        let codex = w.e.provider == Provider::Codex;
        match w.step {
            0 => {
                if codex {
                    w.e.url.clear();
                } else {
                    match llm::address(&url) {
                        Ok(_) if url.contains("YOUR-RESOURCE-NAME") => w.problem = Some(tr("Put the name of your resource into the address").into()),
                        Ok(u) => w.e.url = u,
                        Err(e) => w.problem = Some(jobs::wrong(e).into()),
                    }
                    if w.problem.is_none() && key.is_empty() && w.e.provider.key() == llm::Key::Must && !w.keeps_key() {
                        w.problem = Some(tr("This service needs a key").into());
                    }
                }
                if w.problem.is_none() {
                    (w.step, w.models) = (1, vec![]);
                    self.wizard_test(false);
                }
            }
            1 if model.is_empty() && !codex => w.problem = Some(tr("Choose a model or type its name").into()),
            1 => {
                w.e.model = model;
                w.step = 2;
                if name.is_empty() {
                    let name = if w.e.model.is_empty() { w.e.provider.name() } else { w.e.model.rsplit('/').next().unwrap_or(&w.e.model) };
                    self.st.drafts.insert(Field::ModelName, TextBox::new(name));
                }
            }
            2 => {
                w.e.name = if name.is_empty() { w.e.provider.name().into() } else { name };
                w.step = 3;
            }
            _ => self.wizard_save(),
        }
    }
    /// The key to use now: what was typed, or else the saved one if it was meant for this address.
    fn wizard_key(&self, w: &Wizard) -> String {
        let typed = self.st.draft(Field::ModelKey).trim();
        if typed.is_empty() && w.keeps_key() {
            return smooth_platform::vault::get(&w.e.id).unwrap_or_default();
        }
        typed.into()
    }
    /// See whether anybody answers, or ask the model itself.
    fn wizard_test(&mut self, talk: bool) {
        self.set_field(None);
        let model = self.st.draft(Field::Model).trim().to_string();
        let Some(mut w) = self.st.wizard.take() else { return };
        w.run += 1;
        w.test = Test::Running;
        w.problem = None;
        jobs::test_model(&self.link, w.run, Endpoint { model, ..w.e.clone() }, self.wizard_key(&w), talk);
        self.st.wizard = Some(w);
        self.dirty |= topic::VIEW;
    }
    fn wizard_save(&mut self) {
        let typed = self.st.draft(Field::ModelKey).trim().to_string();
        let Some(w) = &mut self.st.wizard else { return };
        self.dirty |= topic::VIEW;
        if !typed.is_empty() {
            if smooth_platform::vault::put(&w.e.id, &typed).is_err() {
                w.problem = Some(tr("Windows did not keep the key").into());
                return;
            }
        } else if !w.keeps_key() {
            smooth_platform::vault::forget(&w.e.id);
        }
        let e = w.e.clone();
        self.end_wizard();
        self.set(|c| c.models.put(e));
    }
    /// Folders that find their apps by themselves look at what is installed.
    pub fn fill_folders(&mut self) {
        // Before the list is there, everything would seem to be gone.
        if self.st.apps.is_empty() {
            return;
        }
        let mut now = self.st.cfg.bar.folders.clone();
        for f in now.iter_mut().filter(|f| !matches!(f.kind, Purpose::Own | Purpose::Words)) {
            let fits = |a: &&smooth_platform::apps::App| kinds::fits(f.kind, kinds::App { id: &a.id, name: &a.name, target: &a.target, place: &a.place });
            let found: Vec<String> = self.st.apps.iter().filter(fits).map(|a| a.id.clone()).collect();
            f.fill(&found);
        }
        if now != self.st.cfg.bar.folders {
            self.set(|c| c.bar.folders = now);
        }
    }

    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::Name => self.set(|c| c.general.name = t),
            Field::Font => self.set(|c| c.look.font = t),
            Field::Folder if !t.is_empty() => {
                let n = self.st.naming;
                self.set(|c| c.bar.folders.get_mut(n).into_iter().for_each(|f| f.name.clone_from(&t)))
            }
            Field::Hex => {
                if let Some(c) = smooth_core::color::Color::parse(&t) {
                    self.mix(|w| w.hsl = c.hsl());
                }
            }
            Field::Words => {
                let n = self.st.wording;
                self.set(|c| c.bar.folders.get_mut(n).into_iter().for_each(|f| f.words.clone_from(&t)))
            }
            Field::Github => {
                // A pasted address of the profile is fine too.
                let name = t.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or("").to_string();
                self.set(|c| c.feeds.github = name)
            }
            _ => {}
        }
    }

    /// Change the colour on the wheel, and whatever it is for.
    pub fn mix(&mut self, f: impl FnOnce(&mut Wheel)) {
        let Some(w) = &mut self.st.wheel else { return };
        f(w);
        let hex = w.colour().hex();
        let change = (w.to)(hex.clone());
        self.st.drafts.insert(Field::Hex, TextBox::new(&hex));
        self.set(|c| change(c));
        self.dirty |= topic::VIEW | topic::EDIT;
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(smooth_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            self.keep(StashKind::Text(hex.clone()));
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}

/// A part of the settings that is open, and the one it lies in.
fn unfolded(key: &str) -> HashSet<String> {
    let outer = if key.starts_with("folder:") { Some(Island::Folders.id()) } else { Island::from_id(key).filter(|i| i.is_pill()).map(|_| PILLS.to_string()) };
    outer.into_iter().chain([key.to_string()]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_part_is_open_at_a_time() {
        let open = |key: &str| {
            let mut v: Vec<_> = unfolded(key).into_iter().collect();
            v.sort();
            v
        };
        assert_eq!(open("folders"), ["folders"]);
        assert_eq!(open("folder:1"), ["folder:1", "folders"]);
        assert_eq!(open("apps"), ["apps"]);
        assert_eq!(open("memory"), ["memory", PILLS]);
    }
}
