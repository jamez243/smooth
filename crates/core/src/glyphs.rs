//! Pictures to choose from, all of them signs of the Segoe Fluent Icons font that Windows 11 has.

pub const ALL: &[(&str, char)] = &[
    ("folder", '\u{E8B7}'),
    ("game", '\u{E7FC}'),
    ("robot", '\u{E99A}'),
    ("code", '\u{E943}'),
    ("tools", '\u{E90F}'),
    ("globe", '\u{E774}'),
    ("chat", '\u{E8BD}'),
    ("mail", '\u{E715}'),
    ("people", '\u{E716}'),
    ("music", '\u{E90B}'),
    ("video", '\u{E714}'),
    ("film", '\u{E8B2}'),
    ("tv", '\u{E7F4}'),
    ("camera", '\u{E722}'),
    ("picture", '\u{E8B9}'),
    ("brush", '\u{E771}'),
    ("document", '\u{E8A5}'),
    ("calculator", '\u{E8EF}'),
    ("work", '\u{E821}'),
    ("school", '\u{E7BE}'),
    ("books", '\u{E8F1}'),
    ("shop", '\u{E719}'),
    ("home", '\u{E80F}'),
    ("heart", '\u{EB51}'),
    ("star", '\u{E734}'),
    ("idea", '\u{EA80}'),
    ("puzzle", '\u{EA86}'),
    ("cloud", '\u{E753}'),
    ("download", '\u{E896}'),
    ("settings", '\u{E713}'),
    ("phone", '\u{E717}'),
    ("plane", '\u{E709}'),
    ("car", '\u{E804}'),
    ("smile", '\u{E76E}'),
];

pub fn find(name: &str) -> Option<char> {
    ALL.iter().find(|g| g.0 == name).map(|g| g.1)
}
/// Anything else that is written down is the path of a picture.
pub fn picture(icon: &str) -> Option<&str> {
    (!icon.is_empty() && find(icon).is_none()).then_some(icon)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_are_apart_from_paths() {
        for (i, g) in ALL.iter().enumerate() {
            assert!(ALL[i + 1..].iter().all(|o| o.0 != g.0 && o.1 != g.1), "{}", g.0);
        }
        assert_eq!((find("game"), picture("game"), picture(""), picture("C:\\a.png")), (Some('\u{E7FC}'), None, None, Some("C:\\a.png")));
    }
}
