//! COAL, the script language of the status bar.
//!
//! - [`service::ScriptService`]: compiles and runs scripts.
//! - [`service::NativeCall`]: how a function of the game, which a script calls, gets its
//!   parameters and returns a value.
//!
//! The language has the types `float`, `string` and `vector`.  Numbers are `f64` while a
//! script runs, but the numbers in its text, the result of `^` and a part of `%` have
//! only the precision of `f32`.
//!
//! The crate has no ports, because the caller supplies the scripts and the functions of
//! the game.  `SetPrinter` is replaced by the `log` crate, and `ShowStats` is missing: it
//! was never used, and showed the blocks of the old memory allocator.
//!
//! Copyright (C)      2009  Andrew Apted
//!
//! Copyright (C) 1996-1997  Id Software, Inc.
//!
//! Coal is free software; you can redistribute it and/or modify
//! it under the terms of the GNU General Public License as
//! published by the Free Software Foundation; either version 2
//! of the License, or (at your option) any later version.
//!
//! Coal is distributed in the hope that it will be useful, but
//! WITHOUT ANY WARRANTY; without even the implied warranty of
//! MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See
//! the GNU General Public License for more details.
//!
//! Based on QCC (the Quake-C Compiler) and the corresponding
//! execution engine from the Quake source code.

pub mod domain;
pub mod service;
