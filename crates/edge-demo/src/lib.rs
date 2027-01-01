//! Records a game on one level and plays it again, as a basis for tests.  A demo has what
//! each player did in each tic, and a checksum of the state of the game after it.
//!
//! - [`service::RecordingDemoService`]: records until the level is exited.
//! - [`service::PlaybackDemoService`]: plays a demo, and compares the checksum of each tic.
//! - [`port`]: where the game and the file are.
//! - [`adapter`]: the two formats of the file, text and binary.
//! - [`domain::Demo`]: the contents of the file.
//!
//! These demos have nothing in common with those of the original Doom (`.lmp`).
//!
//! Tics in which the game stands still, because of a menu or a pause, are not part of a
//! demo.  Neither are the effects of cheats, console commands and the choices in the menus
//! of RTS scripts: only the checksums show them,
//! and the playback stops there.

pub mod adapter;
pub mod domain;
pub mod port;
pub mod service;
