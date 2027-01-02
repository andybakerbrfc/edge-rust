//! Builds the GL nodes of the levels in a WAD file, and writes them to a GWA file.
//!
//! - [`service::NodeBuilderService`]: builds the nodes of one WAD.
//! - [`port`]: where the WAD comes from, where the GWA goes, who shows the progress, and
//!   what time it is.
//! - [`adapter`]: files and the clock of the system.
//!
//! This is glBSP 2.27, without what EDGE never used.  EDGE always wrote GWA files with
//! the options `-v2 -factor 11 -fast`.  The following is therefore missing: the normal
//! nodes, `BLOCKMAP` and `REJECT`, removing unused or duplicate data, the "One-Sided
//! Window" trick, the formats V1 and V3, and changing a WAD.  A level which is too large
//! for V2 is written as V5.
//!
//! The simulation depends on the result, because it decides the subsectors and the order
//! of the segs.  The files are the same as those of the C version, byte for byte.
//!
//! GL-Friendly Node Builder (C) 2000-2007 Andrew Apted
//!
//! Based on 'BSP 2.3' by Colin Reed, Lee Killough and others.
//!
//! This program is free software; you can redistribute it and/or
//! modify it under the terms of the GNU General Public License
//! as published by the Free Software Foundation; either version 2
//! of the License, or (at your option) any later version.
//!
//! This program is distributed in the hope that it will be useful,
//! but WITHOUT ANY WARRANTY; without even the implied warranty of
//! MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//! GNU General Public License for more details.

pub mod adapter;
pub mod domain;
pub mod port;
pub mod service;
