//! Finds and reads lumps: the named pieces of data in WAD files.
//!
//! - [`service`]: what other crates use.
//! - [`port`]: what the service needs from the outside.
//! - [`adapter`]: implementations of the ports.  Only startup code uses them.
//! - [`domain`]: the types used by all of these.
//!
//! The C++ code uses it through `src/w_wad.rs` of the engine.  The original is
//! `cpp/src/w_wad.cc`, which has this description:
//!
//! This file contains various levels of support for using sprites and
//! flats directly from a PWAD as well as some minor optimisations for
//! patches. Because there are some PWADs that do arcane things with
//! sprites, it is possible that this feature may not always work (at
//! least, not until I become aware of them and support them) and so
//! this feature can be turned off from the command line if necessary.
//!
//! -MH- 1998/03/04
//!
//! Based on the DOOM source code, Copyright (C) 1993-1996 id Software, Inc.
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod adapter;
pub mod domain;
pub mod port;
pub mod service;
