//! Parses RTS files: the scripts ("radius triggers") of levels.
//!
//! - [`service`]: what other crates use.
//! - [`port`]: what the service needs from the outside.
//! - [`adapter`]: implementations of the ports.  Only startup code uses them.
//! - [`domain`]: the types used by all of these.
//!
//! The result is the structure of the scripts: maps, triggers and commands.
//! The names of commands, their place and the number of their parameters are
//! checked.  What the parameters mean, such as that `WAIT` needs a time, is
//! not part of this crate.
//!
//! The grammar is described in `docs/edge-rts-bnf.md`.
//!
//! The engine does not use this crate yet.  The C++ version is
//! `cpp/src/rad_pars.cc`, and `RAD_ParseScript` in `cpp/src/rad_trig.cc`.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod adapter;
pub mod domain;
pub mod port;
pub mod service;
