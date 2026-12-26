//! Brightness: of all screens at once, by the time of day, and a shade over those that take no orders.
use crate::app::App;
use crate::views::topic;
use crate::win;
use smooth_core::date::minutes;
use smooth_core::light::LEAST;
use smooth_platform::power::{Cmd, Screen};
use smooth_platform::util;

/// Even the darkest shade leaves something to see.
const DEEPEST: f32 = 0.85;

impl App {
    /// The brightness of one screen, or of all of them.
    fn dim(&mut self, only: Option<isize>, v: f32) {
        for s in self.st.screens.iter_mut().filter(|s| only.is_none_or(|m| m == s.monitor)) {
            s.level = v;
            if !s.deaf {
                let _ = self.to.light.send(Cmd::Set(s.monitor, v));
            }
        }
        self.shade();
        self.dirty |= topic::SOUND;
    }
    /// What the user sets stays until day or night begins.
    pub fn dim_by_hand(&mut self, only: Option<isize>, v: f32) {
        self.by_hand = Some(self.st.cfg.light.is_day(minutes(util::local_now())));
        self.dim(only, v);
    }
    pub fn by_the_clock(&mut self) {
        let l = &self.st.cfg.light;
        let minute = minutes(util::local_now());
        if !l.auto || self.st.screens.is_empty() || self.by_hand == Some(l.is_day(minute)) {
            return;
        }
        let v = l.level(minute);
        self.by_hand = None;
        if self.lit != Some(v) {
            self.lit = Some(v);
            self.dim(None, v);
        }
    }
    /// The screens told how bright they are.
    pub fn screens_seen(&mut self, mut v: Vec<Screen>) {
        for s in v.iter_mut().filter(|s| s.deaf) {
            // While it is in use its shade knows better than the settings.
            let now = self.st.screens.iter().find(|o| o.monitor == s.monitor && o.deaf).map(|o| o.level);
            let kept = || self.key_of(s.monitor).and_then(|k| self.st.cfg.light.shades.get(k).copied());
            s.level = now.or_else(kept).unwrap_or(1.0);
        }
        if v.iter().map(|s| s.monitor).ne(self.st.screens.iter().map(|s| s.monitor)) {
            self.lit = None;
        }
        self.st.screens = v;
        self.shade();
        self.by_the_clock();
        self.dirty |= topic::SOUND;
    }
    fn key_of(&self, monitor: isize) -> Option<&String> {
        self.st.monitors.iter().find(|m| m.id == monitor).map(|m| &m.key)
    }
    /// Remember how dark the shades are.
    pub fn keep_shades(&mut self) {
        let deaf: Vec<_> = self.st.screens.iter().filter(|s| s.deaf).filter_map(|s| Some((self.key_of(s.monitor)?.clone(), s.level))).collect();
        if !deaf.is_empty() {
            self.set(|c| c.light.shades.extend(deaf));
        }
    }
    /// Put a shade over every screen that needs one, and take away the others.
    fn shade(&mut self) {
        let want: Vec<(isize, f32)> = self.st.screens.iter().filter(|s| s.deaf && s.level < 1.0).map(|s| (s.monitor, (1.0 - s.level.max(LEAST)) * DEEPEST)).collect();
        self.shades.retain(|(m, h)| {
            let stays = want.iter().any(|w| w.0 == *m);
            if !stays {
                win::destroy(*h);
            }
            stays
        });
        for (m, by) in want {
            let h = match self.shades.iter().find(|s| s.0 == m) {
                Some(s) => s.1,
                None => {
                    let Some(r) = self.st.monitors.iter().find(|x| x.id == m) else { continue };
                    let Ok(h) = win::shade(r.x, r.y, r.w, r.h) else { continue };
                    self.shades.push((m, h));
                    h
                }
            };
            win::darken(h, by);
        }
    }
    /// The screens have changed, so the shades have to be made anew.
    pub fn no_shades(&mut self) {
        self.shades.drain(..).for_each(|s| win::destroy(s.1));
        self.st.screens.clear();
        self.lit = None;
    }
    /// Above the bar too, whenever that has come to the front.
    pub fn raise_shades(&self) {
        self.shades.iter().for_each(|s| win::raise(s.1));
    }
}
