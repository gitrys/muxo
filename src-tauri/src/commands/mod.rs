//! The commands of the app layer by topic (ta06 B3). Shared state, events, the start and the
//! command list stay in `lib.rs`; each module takes what it needs from there with `use crate::*`.

pub(crate) mod app;
pub(crate) mod audio;
pub(crate) mod files;
pub(crate) mod folders;
pub(crate) mod mpv;
pub(crate) mod online;
pub(crate) mod servers;
pub(crate) mod services;
pub(crate) mod subtitles;
