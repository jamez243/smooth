//! Focus transitions while an app shows a menu for its tray icon.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuFocus {
    #[default]
    Waiting,
    App,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Foreground {
    Panel,
    Owner,
    Elsewhere,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    KeepWaiting,
    TrackOwner,
    WaitForExit,
    Clear,
    Close,
    Restore,
}

/// What is known once the menu is gone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ended {
    /// The last click was neither in the menu nor on the tray.
    pub outside: bool,
    /// It was in the menu.
    pub chosen: bool,
    /// The program is gone.
    pub gone: bool,
    /// A new window came forward.
    pub opened: bool,
}
impl Ended {
    /// Programs take their time to quit, so what they leave behind counts, not whether they are gone yet.
    fn keeps(self) -> bool {
        !self.outside && (self.gone || self.chosen && !self.opened)
    }
}

impl MenuFocus {
    pub fn change(self, foreground: Foreground, settled: bool, ended: Ended) -> Action {
        match (self, foreground, settled) {
            (_, Foreground::Owner, _) => Action::TrackOwner,
            (Self::App, Foreground::Panel, _) | (_, Foreground::Panel, true) => Action::Clear,
            (Self::Waiting, _, false) => Action::KeepWaiting,
            (Self::App, Foreground::Elsewhere, false) => Action::WaitForExit,
            (_, Foreground::Elsewhere, true) if ended.keeps() => Action::Restore,
            (_, Foreground::Elsewhere, true) => Action::Close,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOTHING: Ended = Ended { outside: false, chosen: false, gone: false, opened: false };

    #[test]
    fn panel_activation_during_a_second_click_does_not_cancel_the_handoff() {
        assert_eq!(MenuFocus::Waiting.change(Foreground::Panel, false, NOTHING), Action::KeepWaiting);
        assert_eq!(MenuFocus::Waiting.change(Foreground::Owner, false, NOTHING), Action::TrackOwner);
        assert_eq!(MenuFocus::App.change(Foreground::Panel, false, NOTHING), Action::Clear);
    }

    #[test]
    fn exit_returns_to_the_tray_but_switching_away_dismisses_it() {
        for m in [MenuFocus::App, MenuFocus::Waiting] {
            let end = |e| m.change(Foreground::Elsewhere, true, e);
            assert_eq!(end(Ended { gone: true, ..NOTHING }), Action::Restore);
            // It still is on its way out.
            assert_eq!(end(Ended { chosen: true, ..NOTHING }), Action::Restore);
            assert_eq!(end(Ended { chosen: true, opened: true, ..NOTHING }), Action::Close);
            assert_eq!(end(Ended { outside: true, gone: true, ..NOTHING }), Action::Close);
            assert_eq!(end(NOTHING), Action::Close);
        }
        assert_eq!(MenuFocus::App.change(Foreground::Elsewhere, false, NOTHING), Action::WaitForExit);
    }
}
