//! The shape of a level: its lines, segs and subsectors, and the BSP tree which finds
//! them.
//!
//! - [`domain::Bsp`]: all of it.  It is calculated once when the level is loaded, and
//!   can only be read afterwards.
//! - [`domain::BspParts`]: what it is made from, as in the level file.
//!
//! The simulation, the renderer and the automap all need the same data, so they share
//! it, usually as an `Arc<Bsp>`.  Everything that can change is not here, but in the
//! crates which use it.  The division is described in `docs/data-structures.md`.
//!
//! Reading the lumps of the level is not here yet.
//!
//! The engine does not use this crate yet.  The C++ version is in
//! `cpp/src/p_setup.cc` and `cpp/src/r_defs.h`.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.
//!
//! Based on the DOOM source code, released by Id Software under the following
//! copyright: Copyright (C) 1993-1996 by id Software, Inc.

pub mod domain;
