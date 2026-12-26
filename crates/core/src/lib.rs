//! Everything the shell decides without asking Windows. All of it is unit-tested.
pub mod agents;
pub mod calc;
pub mod claude;
pub mod codes;
pub mod companion;
pub mod config;
pub mod date;
pub mod edit;
pub mod feeds;
pub mod fit;
pub mod gear;
pub mod i18n;
pub mod ics;
pub mod layout;
pub mod mic;
pub mod phone;
pub mod player;
pub mod quickadd;
pub mod release;
pub mod remind;
pub mod removal;
pub mod search;
pub mod share;
pub mod shelf;
pub mod shortcut;
pub mod spotify;
pub mod stash;
pub mod store;
pub mod tasks;
pub mod toast;
pub mod usage;
pub mod watch;

pub use smooth_shapes::{color, geom, rect, Rect};

/// The one place the product name lives.
pub const APP: &str = "Smooth";
