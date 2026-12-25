//! Plain words that do something: "mute, dark mode, 25-minute timer". Only what is listed here can
//! ever happen, whether a person wrote the words or a model did.
use crate::quickadd::duration;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    Mute(bool),
    /// In hundredths.
    Volume(u8),
    /// Louder or quieter, in hundredths.
    Louder(i32),
    Brightness(u8),
    Dark(bool),
    Timer(i64),
    Focus,
    StopTimer,
    Wifi(bool),
    Bluetooth(bool),
    /// Do not disturb.
    Quiet(bool),
    Play(bool),
    Next,
    Previous,
    Lock,
    /// The id of an app.
    Open(String),
    Todo(String),
    /// Which mode, counted from 0.
    Mode(usize),
}

/// What there is to name. `apps`: ids and names.
pub struct Names<'a> {
    pub apps: &'a [(&'a str, &'a str)],
    pub modes: &'a [&'a str],
}

/// The words a model may answer with.
pub const WORDS: &str = "mute, unmute, volume 40, louder, quieter, brightness 70, dark mode, light mode, timer 25m, focus, stop timer, \
wifi on, wifi off, bluetooth on, bluetooth off, do not disturb on, do not disturb off, play, pause, next song, previous song, lock, \
open APP, todo TEXT, mode NAME";

/// Everything a line asks for, or nothing if any of it is not understood.
pub fn parse(text: &str, names: &Names) -> Option<Vec<Command>> {
    let text = text.trim().trim_end_matches(['.', '!']);
    let mut parts = vec![text];
    for cut in [",", ";", " and then ", " then ", " and ", " oraz ", " i "] {
        parts = parts.iter().flat_map(|p| p.split(cut)).collect();
    }
    let each: Option<Vec<_>> = parts.iter().map(|p| p.trim().trim_start_matches("and ")).filter(|p| !p.is_empty()).map(|p| one(p, names)).collect();
    // "Buy bread and milk" is one thing, not two.
    each.or_else(|| one(text, names).map(|c| vec![c])).filter(|v| !v.is_empty())
}

fn one(text: &str, names: &Names) -> Option<Command> {
    use Command::*;
    let low = text.to_lowercase();
    let mut low = low.trim();
    for polite in [
        "please ",
        "can you ",
        "could you ",
        "set a ",
        "set the ",
        "set ",
        "start a ",
        "start the ",
        "turn the ",
        "turn ",
        "switch the ",
        "switch to ",
        "switch ",
        "go to ",
        "put ",
        "make it ",
        "ustaw ",
        "włącz ",
    ] {
        // "Start" alone is not a command, but "włącz" says that something goes on.
        if let Some(r) = low.strip_prefix(polite) {
            low = r;
        }
    }
    let low = low.trim_end_matches(" please");
    Some(match low {
        "mute" | "sound off" | "off the sound" | "wycisz" => Mute(true),
        "unmute" | "sound on" | "on the sound" => Mute(false),
        "louder" | "volume up" | "up the volume" | "it up" | "głośniej" => Louder(10),
        "quieter" | "volume down" | "down the volume" | "it down" | "ciszej" => Louder(-10),
        "dark" | "dark mode" | "dark theme" | "on dark mode" | "dark mode on" | "ciemny motyw" | "tryb ciemny" => Dark(true),
        "light mode" | "light theme" | "on light mode" | "off dark mode" | "dark mode off" | "jasny motyw" | "tryb jasny" => Dark(false),
        "focus" | "focus timer" | "skupienie" => Focus,
        "stop timer" | "stop the timer" | "timer off" | "off timer" | "off the timer" | "cancel timer" | "cancel the timer" => StopTimer,
        "play" | "resume" | "play music" | "graj" => Play(true),
        "pause" | "pause music" | "stop music" | "stop the music" | "pause the music" | "pauza" => Play(false),
        "next" | "next song" | "next track" | "skip" | "następny" => Next,
        "previous" | "previous song" | "previous track" | "poprzedni" => Previous,
        "lock" | "lock the computer" | "lock the pc" | "lock my pc" | "zablokuj" => Lock,
        _ => return rest(text, low, names),
    })
}
fn rest(text: &str, low: &str, names: &Names) -> Option<Command> {
    for (key, make) in [("wifi", Command::Wifi as fn(bool) -> Command), ("wi-fi", Command::Wifi), ("bluetooth", Command::Bluetooth), ("do not disturb", Command::Quiet), ("dnd", Command::Quiet)] {
        let words: Vec<&str> = low.split_whitespace().filter(|w| *w != "the").collect();
        let words = words.join(" ");
        match words.strip_prefix(key).map(str::trim).or(words.strip_suffix(key).map(str::trim)) {
            Some("on" | "włącz") => return Some(make(true)),
            Some("off" | "wyłącz") => return Some(make(false)),
            // What is only named is meant to begin.
            Some("") if key.starts_with('d') => return Some(make(true)),
            _ => {}
        }
    }
    let after = |keys: &[&str]| keys.iter().find_map(|k| low.strip_prefix(k)).map(str::trim);
    let percent = |s: &str| {
        let s = s.trim_start_matches("to ").trim_end_matches('%').trim_end_matches(" percent").trim();
        s.parse::<u8>().ok().filter(|n| *n <= 100)
    };
    if let Some(n) = after(&["volume ", "głośność "]) {
        return percent(n).map(Command::Volume);
    }
    if let Some(n) = after(&["brightness ", "jasność "]) {
        return percent(n).map(Command::Brightness);
    }
    if let Some(t) = after(&["timer for ", "timer ", "minutnik "]).or(low.strip_suffix(" timer")) {
        return span(t).map(Command::Timer);
    }
    // These keep their capital letters.
    let tail = |keys: &[&str]| {
        keys.iter().find_map(|k| {
            let head: String = text.chars().take(k.chars().count()).collect();
            (head.to_lowercase() == *k).then(|| text[head.len()..].trim()).filter(|t| !t.is_empty())
        })
    };
    if let Some(t) = tail(&["todo: ", "todo ", "to-do ", "to do ", "remind me to ", "add a to-do ", "zadanie "]) {
        return Some(Command::Todo(t.into()));
    }
    let mode = low.strip_suffix(" mode").or(after(&["mode ", "tryb "]));
    if let Some(n) = mode.and_then(|m| names.modes.iter().position(|x| x.to_lowercase() == m)) {
        return Some(Command::Mode(n));
    }
    let app = after(&["open ", "launch ", "start ", "otwórz ", "uruchom "])?;
    let named = |f: &dyn Fn(&str) -> bool| names.apps.iter().find(|a| f(&a.1.to_lowercase())).map(|a| Command::Open(a.0.into()));
    named(&|n| n == app).or_else(|| named(&|n| n.starts_with(app) && app.chars().count() > 2))
}
/// `25-minute`, `10 minutes`, `1 hour`, and what a timer field takes.
fn span(t: &str) -> Option<i64> {
    let mut t = t.replace('-', " ");
    for (long, short) in [("minutes", "m"), ("minute", "m"), ("mins", "m"), ("min", "m"), ("seconds", "s"), ("second", "s"), ("hours", "h"), ("hour", "h")] {
        t = t.replace(&format!(" {long}"), short);
    }
    duration(&t)
}

/// Tells a model that it may answer with words from the list.
pub fn teach(modes: &[&str]) -> String {
    let modes: String = modes.join("; ").chars().filter(|c| !c.is_control()).collect();
    let modes = if modes.is_empty() { modes } else { format!(" The modes are: {modes}.") };
    format!(
        "If, and only if, the user asks you to do something on this PC and the words below can do it, answer with one line: \
         DO: followed by the words, separated by commas. Never claim to have done anything.\nWords: {WORDS}.{modes}"
    )
}
/// What such an answer wants done.
pub fn wanted(answer: &str, names: &Names) -> Option<Vec<Command>> {
    let line = answer.trim().lines().next()?.trim();
    parse(line.strip_prefix("DO:")?, names)
}

#[cfg(test)]
mod tests {
    use super::Command::*;
    use super::*;
    fn say(t: &str) -> Option<Vec<Command>> {
        parse(t, &Names { apps: &[("n", "Notepad"), ("s", "Steam"), ("c", "Command and Conquer")], modes: &["Work", "Gaming"] })
    }
    #[test]
    fn several_things_at_once() {
        assert_eq!(say("mute, dark mode, 25-minute timer"), Some(vec![Mute(true), Dark(true), Timer(1500)]));
        assert_eq!(say("Turn off wifi and open notepad."), Some(vec![Wifi(false), Open("n".into())]));
        assert_eq!(say("turn the wifi off then turn on bluetooth"), Some(vec![Wifi(false), Bluetooth(true)]));
        assert_eq!(say("set volume to 40%, louder"), Some(vec![Volume(40), Louder(10)]));
        assert_eq!(say("gaming mode and set a timer for 1 hour"), Some(vec![Mode(1), Timer(3600)]));
        assert_eq!(say("do not disturb, lock"), Some(vec![Quiet(true), Lock]));
        assert_eq!(say("dnd off; next song"), Some(vec![Quiet(false), Next]));
    }
    #[test]
    fn one_thing_with_an_and_in_it() {
        assert_eq!(say("remind me to buy Bread and milk"), Some(vec![Todo("buy Bread and milk".into())]));
        assert_eq!(say("open command and conquer"), Some(vec![Open("c".into())]));
    }
    #[test]
    fn half_understood_is_not_understood() {
        for t in ["mute the neighbours", "mute, and format my disk", "open the door", "volume 400", "what is dark mode", "wifi", "", " , ", "shut down", "open st"] {
            assert_eq!(say(t), None, "{t}");
        }
    }
    #[test]
    fn a_model_has_the_same_words() {
        let names = Names { apps: &[("s", "Steam")], modes: &[] };
        assert_eq!(wanted("DO: open Steam, volume 20\nDone!", &names), Some(vec![Open("s".into()), Volume(20)]));
        for no in ["I would DO: mute", "DO: delete everything", "DO:", "mute"] {
            assert_eq!(wanted(no, &names), None, "{no}");
        }
        for w in WORDS.split(", ").filter(|w| !w.contains(['A', 'T', 'N'])) {
            assert!(say(w).is_some(), "{w}");
        }
        assert!(teach(&["Wo\nrk", "Play"]).contains("are: Work; Play.") && !teach(&[]).contains("modes"));
    }
}
