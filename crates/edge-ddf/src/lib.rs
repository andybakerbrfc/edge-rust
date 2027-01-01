//! Parses DDF files: the definitions of things, weapons, levels and so on.
//!
//! - [`service`]: what other crates use.
//! - [`port`]: what the service needs from the outside.
//! - [`adapter`]: implementations of the ports.  Only startup code uses them.
//! - [`domain`]: the types used by all of these.
//!
//! This has two steps.  Parsing returns the structure of a file: entries,
//! fields and values.  Applying it changes the models in `edge-core`.  So far,
//! this is possible for sounds, animations, switches and playlists.
//!
//! The grammar is described in `docs/edge-ddf-bnf.md`.
//!
//! The engine does not use this crate yet.  The C++ version is
//! `DDF_MainReadFile` in `cpp/ddf/main.cc`.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod adapter;
pub mod domain;
pub mod port;
pub mod service;
