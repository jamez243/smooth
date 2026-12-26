//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod calc;
pub mod chats;
pub mod codes;
pub mod commands;
pub mod config;
pub mod date;
pub mod edit;
pub mod feeds;
pub mod glyphs;
pub mod google;
pub mod i18n;
pub mod ics;
pub mod kinds;
pub mod layout;
pub mod llm;
pub mod local;
pub mod own;
pub mod quickadd;
pub mod release;
pub mod removal;
pub mod search;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod theme;
pub mod toast;
pub mod tray_menu;
pub mod usage;

pub use smooth_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Smooth";
