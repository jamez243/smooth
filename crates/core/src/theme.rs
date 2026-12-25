//! A whole look in one small file, to keep and to give away. It holds colours, sizes and shapes and
//! nothing about the one who made it: no apps, no paths, no names of folders.
use crate::config::{Config, Skin};
use toml::{Table, Value};

/// No honest look is longer.
pub const LIMIT: usize = 64 * 1024;
/// What belongs to a look, by section of the settings.
const PARTS: [(&str, &[&str]); 3] =
    [("general", &["size"]), ("look", &["theme", "glass", "tint", "accent", "font", "style", "speed", "marquee", "album_colour"]), ("bar", &["edge", "height", "full", "magnify", "labels", "skins"])];

pub fn write(cfg: &Config) -> String {
    let mut cfg = cfg.clone();
    // A picture lies on this PC only, and its path tells whose it is.
    cfg.bar.skins.values_mut().for_each(plain_icon);
    let all = Table::try_from(&cfg).unwrap_or_default();
    let mut out = Table::new();
    for (section, keys) in PARTS {
        let Some(t) = all.get(section).and_then(Value::as_table) else { continue };
        let kept: Table = t.iter().filter(|(k, _)| keys.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
        out.insert(section.into(), Value::Table(kept));
    }
    format!("# A theme for Smooth. Open it in Settings, Appearance.\n\n{}", toml::to_string_pretty(&out).unwrap_or_default())
}

/// The settings with that look, or `None` if there is none in the text. Whatever does not belong to
/// a look, or makes no sense, is left out.
pub fn read(text: &str, cfg: &Config) -> Option<Config> {
    let text = fenced(text);
    if text.len() > LIMIT {
        return None;
    }
    let theirs = text.parse::<Table>().ok()?;
    let mut any = false;
    let mut now = Table::try_from(cfg).ok()?;
    for (section, keys) in PARTS {
        let Some(t) = theirs.get(section).and_then(Value::as_table) else { continue };
        for (k, v) in t.iter().filter(|(k, _)| keys.contains(&k.as_str())) {
            let mut tried = now.clone();
            tried.get_mut(section)?.as_table_mut()?.insert(k.clone(), v.clone());
            if Value::Table(tried.clone()).try_into::<Config>().is_ok() {
                now = tried;
                any = true;
            }
        }
    }
    let mut new: Config = Value::Table(now).try_into().ok()?;
    if theirs.get("bar").and_then(|b| b.get("skins")).is_some() {
        new.bar.skins.values_mut().for_each(plain_icon);
    }
    new.look.font = new.look.font.chars().filter(|c| !c.is_control()).take(64).collect();
    new.repair();
    any.then_some(new)
}
fn plain_icon(s: &mut Skin) {
    if crate::glyphs::find(&s.icon).is_none() {
        s.icon.clear();
    }
}
/// Put the look of one into the other, with everything that belongs to it.
pub fn copy(from: &Config, to: &mut Config) {
    to.general.size = from.general.size;
    to.look = from.look.clone();
    let (a, b) = (from.bar.clone(), &mut to.bar);
    (b.edge, b.height, b.full, b.magnify, b.labels, b.skins) = (a.edge, a.height, a.full, a.magnify, a.labels, a.skins);
}
/// What stands between the first pair of fences, as models like to write, or everything.
fn fenced(text: &str) -> &str {
    let Some((_, rest)) = text.split_once("```") else { return text };
    let rest = rest.split_once('\n').map_or("", |x| x.1);
    rest.split("```").next().unwrap_or(rest)
}

/// Ask a model for a look.
pub fn wish(words: &str) -> String {
    let words: String = words.chars().map(|c| if c.is_control() { ' ' } else { c }).take(500).collect();
    format!(
        "Design a theme for a taskbar on Windows that fits this description: \"{}\"\n\n\
         Answer with nothing but TOML in exactly this shape. The comments say what is allowed.\n\n\
         [look]\n\
         theme = \"dark\" # dark, light\n\
         glass = \"live\" # live (blurred windows shine through), wallpaper, solid\n\
         tint = 0.6 # 0.3 clear to 0.95 nearly solid\n\
         accent = \"#7aa2ff\" # any #rrggbb that can be read on the theme\n\
         style = \"springy\" # springy, calm\n\
         speed = \"normal\" # relaxed, normal, snappy\n\n\
         [bar]\n\
         full = false # one strip behind the whole bar\n\
         height = 40 # 28 to 72\n\n\
         # Any of: pill, apps, status, pills, folders, tray. Leave out those that keep plain glass.\n\
         [bar.skins.pill]\n\
         fill = \"glass\" # glass, shade, colour, outline, none\n\
         colour = \"#112233\" # for shade, colour and outline\n\
         hover = \"#334455\" # under the pointer\n\
         space = 0 # -6 to 24, more room between things\n",
        words.replace('"', "'")
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::*;
    #[test]
    fn a_look_travels_without_its_owner() {
        let mut c = Config::default();
        c.general.name = "Secret".into();
        c.bar.pins = Some(vec!["C:\\Secret.exe".into()]);
        c.bar.add_folder("Secret");
        c.look.accent = "#112233".into();
        c.bar.height = 52.0;
        c.bar.dress("pill", |s| (s.fill, s.icon) = (Fill::Colour, "C:\\Secret.png".into()));
        c.bar.dress("cpu", |s| s.icon = crate::glyphs::ALL[0].0.into());
        let t = write(&c);
        assert!(!t.contains("Secret") && t.contains("#112233"), "{t}");
        let mut mine = Config::default();
        mine.general.name = "Me".into();
        let got = read(&t, &mine).unwrap();
        assert_eq!((got.general.name.as_str(), got.bar.height, got.look.accent.as_str()), ("Me", 52.0, "#112233"));
        assert_eq!((got.bar.skin(Island::Pill).fill, got.bar.skin(Island::Cpu).icon.as_str()), (Fill::Colour, crate::glyphs::ALL[0].0));
        assert!(got.bar.pins.is_none() && got.bar.folders.is_empty());
    }
    #[test]
    fn a_bad_file_does_little() {
        let mine = Config::default();
        assert_eq!((read("nonsense", &mine), read("", &mine), read("[bar]\npins = [\"x\"]\n[ai]\nsources=[\"https://evil\"]", &mine)), (None, None, None));
        assert_eq!(read(&format!("[look]\ntint = 0.5\n#{}", "x".repeat(LIMIT)), &mine), None);
        let c = read("Here you go:\n```toml\n[look]\ntheme = \"light\"\nglass = \"gold\"\ntint = 40\naccent = \"red\"\n[bar]\nheight = 9000\npins = [\"x\"]\n```\nEnjoy!", &mine).unwrap();
        assert_eq!((c.look.theme, c.look.glass, c.look.tint, c.look.accent.as_str(), c.bar.height, c.bar.pins), (Theme::Light, Glass::Live, 0.95, "", 72.0, None));
    }
    #[test]
    fn the_example_for_models_is_right() {
        let w = wish("x");
        let c = read(&w[w.find("[look]").unwrap()..], &Config::default()).unwrap();
        assert_eq!((c.look.accent.as_str(), c.bar.skins.contains_key("pill")), ("#7aa2ff", true));
    }
}
