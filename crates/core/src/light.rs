//! Brightness of the screens by the time of day.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const DAY: i64 = 24 * 60;
/// How long going from one to the other takes, in minutes.
pub const FADE: i64 = 30;
/// A screen is never made so dark that nobody finds the way back.
pub const LEAST: f32 = 0.05;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Light {
    pub auto: bool,
    pub day: f32,
    pub night: f32,
    /// Minutes after midnight when day and night begin.
    pub dawn: i64,
    pub dusk: i64,
    /// Screens that take no orders and are darkened by a shade instead, by name.
    pub shades: BTreeMap<String, f32>,
}
impl Default for Light {
    fn default() -> Self {
        Self { auto: false, day: 0.8, night: 0.35, dawn: 7 * 60, dusk: 20 * 60, shades: BTreeMap::new() }
    }
}
impl Light {
    pub fn repair(&mut self) {
        let fix = |v: f32, or: f32| if v.is_finite() { v.clamp(LEAST, 1.0) } else { or };
        (self.day, self.night) = (fix(self.day, 0.8), fix(self.night, 0.35));
        (self.dawn, self.dusk) = (self.dawn.rem_euclid(DAY), self.dusk.rem_euclid(DAY));
        self.shades.values_mut().for_each(|v| *v = fix(*v, 1.0));
        self.shades.retain(|_, v| *v < 1.0);
    }
    fn since(start: i64, minute: i64) -> i64 {
        (minute - start).rem_euclid(DAY)
    }
    pub fn is_day(&self, minute: i64) -> bool {
        Self::since(self.dawn, minute) < Self::since(self.dusk, minute)
    }
    /// The brightness for a minute of the day, 0–1.
    pub fn level(&self, minute: i64) -> f32 {
        let day = self.is_day(minute);
        let (from, to, start) = if day { (self.night, self.day, self.dawn) } else { (self.day, self.night, self.dusk) };
        let t = (Self::since(start, minute) as f32 / FADE as f32).min(1.0);
        ((from + (to - from) * t) * 100.0).round() / 100.0
    }
    /// Move the beginning of the day, or of the night, by so many minutes.
    pub fn shift(&mut self, day: bool, by: i64) {
        let start = if day { &mut self.dawn } else { &mut self.dusk };
        *start = (*start + by).rem_euclid(DAY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_light_follows_the_day() {
        let l = Light { day: 1.0, night: 0.4, ..Default::default() };
        for (m, want) in [(12 * 60, 1.0), (7 * 60, 0.4), (7 * 60 + 15, 0.7), (7 * 60 + 30, 1.0), (20 * 60, 1.0), (20 * 60 + 15, 0.7), (23 * 60, 0.4), (3 * 60, 0.4)] {
            assert_eq!(l.level(m), want, "{m}");
        }
        assert!(l.is_day(7 * 60) && l.is_day(19 * 60 + 59) && !l.is_day(20 * 60) && !l.is_day(6 * 60 + 59));
    }
    #[test]
    fn a_night_worker_has_the_day_across_midnight() {
        let l = Light { day: 1.0, night: 0.2, dawn: 22 * 60, dusk: 6 * 60, ..Default::default() };
        assert_eq!((l.level(0), l.level(12 * 60)), (1.0, 0.2));
        let same = Light { dawn: 60, dusk: 60, ..l };
        assert!((0..DAY).all(|m| (0.2..=1.0).contains(&same.level(m))));
    }
    #[test]
    fn nonsense_is_put_right() {
        let mut l = Light { day: f32::NAN, night: 0.0, dawn: -30, dusk: 5000, ..Default::default() };
        l.shades = [("a", 1.0), ("b", 0.0), ("c", f32::NAN)].map(|(k, v)| (k.to_string(), v)).into();
        l.repair();
        assert_eq!((l.day, l.night, l.dawn, l.dusk), (0.8, LEAST, DAY - 30, 5000 - 3 * DAY));
        assert_eq!(l.shades.into_iter().collect::<Vec<_>>(), [("b".to_string(), LEAST)]);
        let mut l = Light::default();
        l.shift(true, -8 * 60);
        assert_eq!(l.dawn, 23 * 60);
    }
}
