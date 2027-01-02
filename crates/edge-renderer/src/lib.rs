//! Draws the game world.  So far, this is only what it needs to know of it.
//!
//! - [`domain::Rworld`]: all of the following together.
//! - [`domain::RendererState`]: the part of it which savegames need, because nobody else
//!   knows it.
//! - [`domain::Rmap`]: the sectors and lines.
//! - [`domain::Rplayer`]: the view of a player, and [`domain::RplayerStore`], all of them.
//! - [`domain::Robj`]: a map object, with the data that is needed to draw it.
//! - [`domain::RobjStore`]: all of them, kept up to date with the events of the
//!   simulation.
//!
//! This crate does not know the simulation, `edge-playsim`, or the automap,
//! `edge-automap`.  The division is
//! described in `docs/data-structures.md`.
//!
//! The engine does not use this crate yet.  The C++ version is in `cpp/src/r_*.cc`,
//! which read the structures of the simulation.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod domain;
