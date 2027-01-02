//! Parses RTS files: the scripts ("radius triggers") of levels.
//!
//! - [`service`]: what other crates use.
//! - [`port`]: what the service needs from the outside.
//! - [`adapter`]: implementations of the ports.  Only startup code uses them.
//! - [`domain`]: the types used by all of these.
//!
//! The result is a [`RadScript`](edge_core::domain::RadScript) for each trigger, with
//! typed properties and actions.  Running the scripts is not part of this crate.
//!
//! The grammar is described in `docs/edge-rts-bnf.md`.
//!
//! The engine uses it through `src/w_rts.rs`.  The original, now deleted, was
//! `cpp/src/rad_pars.cc`, and `RAD_ParseScript` in `cpp/src/rad_trig.cc`.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod adapter;
pub mod domain;
pub mod port;
pub mod service;
