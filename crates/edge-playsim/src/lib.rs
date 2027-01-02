//! The simulation of the game world ("play simulation").  So far, these are only its
//! central structures.
//!
//! - [`domain::Map`]: the sectors and lines of the level, as far as they can change.
//! - [`domain::Player`]: a player.
//! - [`domain::Mobj`]: a map object, with the data that the simulation needs.
//! - [`domain::MobjStore`]: all map objects of the level.
//!
//! What others need is in `edge-renderer`, `edge-sfx` and `edge-hud`.  This crate does
//! not know them.  It reports changes as a list of
//! [`GameEvent`](edge_core::domain::GameEvent)s.
//!
//! The division is described in `docs/data-structures.md`.
//!
//! The engine does not use this crate yet.  The C++ versions are in
//! `cpp/src/p_mobj.h`, `cpp/src/r_defs.h` and `cpp/src/e_player.h`.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.
//!
//! Based on the DOOM source code, released by Id Software under the following
//! copyright: Copyright (C) 1993-1996 by id Software, Inc.

pub mod domain;
