//! What the parsers of text files have in common: the text itself, mistakes
//! and where they are, options and the comparison of names.
//!
//! It is used by `edge-ddf` and `edge-rts`, which do not depend on each other.
//! There is nothing to read or write here, so the crate has only a
//! [`domain`].
//!
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

pub mod domain;
