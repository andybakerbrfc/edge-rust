//! Support for Boom's `ANIMATED` and `SWITCHES` lumps, which define animations
//! and switches in a binary format.
//!
//! [`service`] is what other crates use.  It adds the definitions to the models
//! in `edge-core`.  The caller supplies the contents of the lumps, so there are
//! no ports.
//!
//! The engine uses it through `src/w_ddf.rs`.  The originals were
//! `DDF_ParseANIMATED` in `cpp/ddf/anim.cc` and `DDF_ParseSWITCHES` in
//! `cpp/ddf/switch.cc`.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod service;
