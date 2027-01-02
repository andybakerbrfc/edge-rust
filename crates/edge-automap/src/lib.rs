//! The automap.  So far, this is what it knows of the level, how it decides what to
//! show, and the state of its window.  The drawing and the keys are not here yet.
//!
//! - [`domain::AutomapLevel`]: the level, kept up to date with the events of the
//!   simulation.
//! - [`domain::AutomapView`]: the visible part of it, the marks and the options.
//!
//! This crate knows neither the simulation, `edge-playsim`, nor the renderer,
//! `edge-renderer`.  Only the renderer knows which lines the player has seen.  The
//! caller asks it and tells the automap, see [`domain::AutomapLevel::line_colour`].
//! The shape of the level is in `edge-bsp`.  The division is described in
//! `docs/data-structures.md`.
//!
//! The engine does not use this crate yet.  The C++ version is `cpp/src/am_map.cc`.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.
//!
//! Based on the DOOM source code, released by Id Software under the following
//! copyright: Copyright (C) 1993-1996 by id Software, Inc.

pub mod domain;
