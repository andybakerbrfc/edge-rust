//! The models of the game.  They are in [`domain`].
//!
//! Other crates depend on this one, and it depends on none of them.  It does
//! not know where a model comes from: `edge-ddf` creates definitions from DDF
//! files.
//!
//! The engine reads the definitions with it, and then copies them into the C++
//! versions in `cpp/ddf/`.  It does not use the rest yet.
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod domain;
