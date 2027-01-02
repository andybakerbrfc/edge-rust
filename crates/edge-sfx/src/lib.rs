//! Plays the sound effects.  So far, this is only what it needs to know of the
//! objects which make a sound.
//!
//! - [`domain::Sobj`]: something that makes a sound, with its position.
//! - [`domain::SobjStore`]: all of them, kept up to date with the events of the
//!   simulation.
//!
//! This crate does not know the simulation, `edge-playsim`.  The division is
//! described in `docs/data-structures.md`.
//!
//! The engine does not use this crate yet.  The C++ version is
//! `cpp/src/s_sound.cc`.  Choosing and mixing channels is not part of this crate
//! yet.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod domain;
