//! The status bar ("heads-up display").  So far, this is only what it needs to know of
//! the players.
//!
//! - [`domain::HudPlayer`]: a player, with the functions which the scripts of the
//!   status bar can call.
//! - [`domain::HudPlayerStore`]: all of them, kept up to date with the events of the
//!   simulation.
//!
//! This crate does not know the simulation, `edge-playsim`.  The division is
//! described in `docs/data-structures.md`.
//!
//! The engine does not use this crate yet.  The C++ version is
//! `cpp/src/vm_player.cc`, which reads `player_t`.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod domain;
