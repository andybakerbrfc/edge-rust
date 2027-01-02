//! EDGE Level Loading/Setup Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_setup.cc`.  Unlike C++, it checks every number in the
//! level which is an index, and ends the program if one is wrong.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::alloc::{Layout, alloc_zeroed, dealloc, handle_alloc_error};
use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_int, c_uint};
use std::ptr;

use log::{debug, info, warn};

use crate::bridge::I_Error;
use crate::m_bbox::{BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP, M_AddToBox, M_ClearBox};
use crate::m_math::{angle_t, vec2_t};
use crate::play::SYS_ASSERT;
use crate::play::constants::{
    ILF_Null, INS_Flat, INS_Texture, MLF_TwoSided, NF_V5_SUBSECTOR, ST_HORIZONTAL, ST_NEGATIVE,
    ST_POSITIVE, ST_VERTICAL, VISIBLE, sk_baby, sk_nightmare,
};
use crate::play::cpp::{
    AM_InitLevel, DDF_BoomClearGenTypes, DDF_BoomGetGenLine, DDF_BoomGetGenSector,
    DDF_IsBoomLineType, DDF_IsBoomSectorType, E_ProgressMessage, G_AddCoopStart,
    G_AddDeathmatchStart, G_AddHubStart, G_AddVoodooDoll, G_ClearBodyQueue, G_ClearPlayerStarts,
    G_FindCoopPlayer, R_ComputeSkyHeights, RGL_UpdateSkyBoxTextures, S_ChangeChannelNum,
    S_ChangeMusic, S_StopFX, S_StopLevelFX, W_ImageLookup, W_PrecacheLevel, bridge_colourmap,
    bridge_currmap_autotag, bridge_currmap_lump, bridge_currmap_music, bridge_goobers,
    bridge_language, bridge_linetype, bridge_mobjtype_by_number, bridge_sectortype, deathmatch,
    gameskill, level_flags, numplayers, precache,
};
use crate::play::ddf::line::{SLIDE_None, line_manual, linetype_c, sectortype_c};
use crate::play::ddf::thing::{
    EF_EXTRA, EF_MONSTER, MF_AMBUSH, MF_NOTDMATCH, MF_SPAWNCEILING, mobjtype_c,
};
use crate::play::p_blockmap::{
    P_CreateThingBlockMap, P_DestroyBlockMap, P_FreeSectorTouchNodes, P_GenerateBlockMap,
};
use crate::play::p_enemy::P_FreeShootSpots;
use crate::play::p_forces::P_DestroyAllForces;
use crate::play::p_lights::{P_DestroyAllAmbientSFX, P_DestroyAllLights};
use crate::play::p_maputl::P_RecomputeGapsAroundSector;
use crate::play::p_mobj::{
    P_MobjCreateObject, P_RemoveItemsInQue, itemquehead, mobjlisthead, spawnpoint_t,
};
use crate::play::p_plane::{P_DestroyAllPlanes, P_DestroyAllSliders};
use crate::play::p_spec::{P_SpawnSpecials1, P_SpawnSpecials2};
use crate::play::r_defs::{
    SECLIST_MAX, divline_t, extrafloor_t, line_t, node_t, sector_t, seg_t, side_t, subsector_t,
    vertex_seclist_t, vgap_t,
};
use crate::play::r_misc::{R_PointInSubsector, R_PointToAngle, R_PointToDist, root_node};
use crate::random::P_Random;
use crate::w_wad::{
    W_CacheLumpNum2, W_CheckNumForName2, W_DoneWithLump, W_GetNumForName2, W_LumpLength,
    W_VerifyLumpName,
};

const SEG_INVALID: *mut seg_t = ptr::without_provenance_mut(-3_isize as usize);
const SUB_INVALID: *mut subsector_t = ptr::without_provenance_mut(-3_isize as usize);

// From cpp/src/dm_defs.h

const MTF_AMBUSH: c_int = 8;
const MTF_NOT_SINGLE: c_int = 16;
const MTF_NOT_DM: c_int = 32;
const MTF_NOT_COOP: c_int = 64;
const MTF_FRIEND: c_int = 128;
const MTF_RESERVED: c_int = 256;
const MTF_EXFLOOR_MASK: c_int = 0x3C00;
const MTF_EXFLOOR_SHIFT: c_int = 10;

// From cpp/src/dm_data.h: the lumps of a level, after its name

const ML_THINGS: c_int = 1;
const ML_LINEDEFS: c_int = 2;
const ML_SIDEDEFS: c_int = 3;
const ML_VERTEXES: c_int = 4;
const ML_SECTORS: c_int = 8;
const ML_BEHAVIOR: c_int = 11;

const ML_GL_VERT: c_int = 1;
const ML_GL_SEGS: c_int = 2;
const ML_GL_SSECT: c_int = 3;
const ML_GL_NODES: c_int = 4;

// From cpp/src/dm_structs.h

/// Indicates a GL-specific vertex
const SF_GL_VERTEX: c_uint = 1 << 15;
/// Indicates a GL-specific vertex (V3 and V5 formats)
const SF_GL_VERTEX_V3: c_uint = 1 << 30;
const SF_GL_VERTEX_V5: c_uint = 1 << 31;
/// Indicate a leaf.
const NF_SUBSECTOR: c_uint = 1 << 15;

// From cpp/ddf/main.h

const GRAVITY: f32 = 8.0;
const FRICTION: f32 = 0.9063;
const VISCOSITY: f32 = 0.0;
const DRAG: f32 = 0.99;

static mut level_active: bool = false;

//
// MAP related Lookup tables.
// Store VERTEXES, LINEDEFS, SIDEDEFS, etc.
//
#[unsafe(no_mangle)]
pub static mut numvertexes: c_int = 0;
#[unsafe(no_mangle)]
pub static mut vertexes: *mut vec2_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut num_gl_vertexes: c_int = 0;
#[unsafe(no_mangle)]
pub static mut gl_vertexes: *mut vec2_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut numsegs: c_int = 0;
#[unsafe(no_mangle)]
pub static mut segs: *mut seg_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut numsectors: c_int = 0;
#[unsafe(no_mangle)]
pub static mut sectors: *mut sector_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut numsubsectors: c_int = 0;
#[unsafe(no_mangle)]
pub static mut subsectors: *mut subsector_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut numextrafloors: c_int = 0;
#[unsafe(no_mangle)]
pub static mut extrafloors: *mut extrafloor_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut numnodes: c_int = 0;
#[unsafe(no_mangle)]
pub static mut nodes: *mut node_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut numlines: c_int = 0;
#[unsafe(no_mangle)]
pub static mut lines: *mut line_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut numsides: c_int = 0;
#[unsafe(no_mangle)]
pub static mut sides: *mut side_t = ptr::null_mut();

#[unsafe(no_mangle)]
pub static mut numvertgaps: c_int = 0;
#[unsafe(no_mangle)]
pub static mut vertgaps: *mut vgap_t = ptr::null_mut();

// bbox used
static mut dummy_bbox: [f32; 4] = [0.0; 4];

/// `epi::crc32_c`, a checksum.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct crc32_c {
    pub crc: u32,
}

impl crc32_c {
    const fn new() -> crc32_c {
        crc32_c { crc: 1 }
    }

    /// The checksum after more data.
    pub fn AddBlock(self, data: &[u8]) -> crc32_c {
        let mut s1 = self.crc & 0xFFFF;
        let mut s2 = self.crc >> 16;

        for &byte in data {
            s1 = (s1 + u32::from(byte)) % 65521;
            s2 = (s2 + s1) % 65521;
        }

        crc32_c { crc: s2 << 16 | s1 }
    }
}

#[unsafe(no_mangle)]
pub static mut mapsector_CRC: crc32_c = crc32_c::new();
#[unsafe(no_mangle)]
pub static mut mapline_CRC: crc32_c = crc32_c::new();
#[unsafe(no_mangle)]
pub static mut mapthing_CRC: crc32_c = crc32_c::new();

#[unsafe(no_mangle)]
pub static mut mapthing_NUM: c_int = 0;

static mut v5_nodes: bool = false;

thread_local! {
    /// The memory of all arrays of the level.
    static LEVEL_ARRAYS: RefCell<Vec<(*mut u8, Layout)>> = const { RefCell::new(Vec::new()) };

    static unknown_thing_map: RefCell<HashMap<c_int, c_int>> = RefCell::new(HashMap::new());
}

/// Makes an array which exists until the level ends.  All its bytes are 0.
///
/// # Safety
///
/// This must be a valid value of `T`.
unsafe fn new_array<T>(count: c_int) -> *mut T {
    let layout = match Layout::array::<T>(count.max(1) as usize) {
        Ok(layout) => layout,
        Err(_) => I_Error("Level is too large.\n"),
    };
    // SAFETY: the size is not 0
    let array = unsafe { alloc_zeroed(layout) };
    if array.is_null() {
        handle_alloc_error(layout);
    }
    LEVEL_ARRAYS.with_borrow_mut(|arrays| arrays.push((array, layout)));
    array.cast()
}

/// The name of the current level, for messages.
fn level_name() -> String {
    // SAFETY: there is always a current level when one is loaded
    unsafe {
        CStr::from_ptr(bridge_currmap_lump())
            .to_string_lossy()
            .into_owned()
    }
}

/// A copy of the contents of a lump of the level.
fn load_lump(lump: c_int, name: &CStr) -> Vec<u8> {
    // SAFETY: the name is a C string, and the data exists until W_DoneWithLump
    unsafe {
        if !W_VerifyLumpName(lump, name.as_ptr()) {
            I_Error(&format!(
                "Bad WAD: level {} missing {}.\n",
                level_name(),
                name.to_string_lossy()
            ));
        }

        let length = W_LumpLength(lump) as usize;
        if length == 0 {
            return Vec::new();
        }

        // Load data into cache.
        let data = W_CacheLumpNum2(lump);
        let copy = std::slice::from_raw_parts(data.cast::<u8>(), length).to_vec();

        // Free buffer memory.
        W_DoneWithLump(data);
        copy
    }
}

/// One entry of a lump, with the numbers of cpp/src/dm_structs.h at their offsets.
#[derive(Clone, Copy)]
struct Record<'a>(&'a [u8]);

impl Record<'_> {
    fn u16(&self, at: usize) -> u16 {
        u16::from_le_bytes([self.0[at], self.0[at + 1]])
    }

    fn s16(&self, at: usize) -> i16 {
        self.u16(at) as i16
    }

    fn u32(&self, at: usize) -> u32 {
        u32::from(self.u16(at)) | u32::from(self.u16(at + 2)) << 16
    }

    fn s32(&self, at: usize) -> i32 {
        self.u32(at) as i32
    }

    /// The name of an image, with a zero at the end.
    fn name(&self, at: usize) -> [c_char; 9] {
        let mut name = [0; 9];
        for (to, &from) in name.iter_mut().zip(&self.0[at..at + 8]) {
            if from == 0 {
                break;
            }
            *to = from as c_char;
        }
        name
    }
}

/// The entries of a lump.  A rest at the end which is too short is ignored.
fn records(data: &[u8], size: usize) -> impl ExactSizeIterator<Item = Record<'_>> {
    data.chunks_exact(size).map(Record)
}

// The sizes of the entries

const RAW_VERTEX: usize = 4;
const RAW_V2_VERTEX: usize = 8;
const RAW_LINEDEF: usize = 14;
const RAW_HEXEN_LINEDEF: usize = 16;
const RAW_SIDEDEF: usize = 30;
const RAW_SECTOR: usize = 26;
const RAW_THING: usize = 10;
const RAW_HEXEN_THING: usize = 20;
const RAW_GL_SEG: usize = 10;
const RAW_V3_SEG: usize = 16;
const RAW_NODE: usize = 28;
const RAW_V5_NODE: usize = 32;
const RAW_SUBSEC: usize = 4;
const RAW_V3_SUBSEC: usize = 8;

/// A macro in C++.
fn FLOAT_2_ANG(n: f32) -> angle_t {
    let n = if n < 0.0 { 360.0 + n } else { n };

    // 360 degrees are 0
    (n / 360.0 * 4294967296.0) as i64 as angle_t
}

// All unsafe functions below have the same condition.  The public ones repeat it.
//
// # Safety
//
// Only the main thread may call them, in the order of `P_SetupLevel`.

fn CheckEvilutionBug(data: &mut [u8]) {
    // The IWAD for TNT Evilution has a bug in MAP31 which prevents
    // the yellow keycard from appearing (the "Multiplayer Only" flag
    // is set), and the level cannot be completed.  This fixes it.

    const Y_key_data: [u8; 10] = [0x59, 0xf5, 0x48, 0xf8, 0, 0, 6, 0, 0x17, 0];

    const Y_key_offset: usize = 0x125C;

    let Some(data) = data.get_mut(Y_key_offset..Y_key_offset + 10) else {
        return;
    };

    if data != Y_key_data {
        return;
    }

    info!("Detected TNT MAP31 bug, adding fix.");

    data[8] &= !(MTF_NOT_SINGLE as u8);
}

/// Vertices of 16 bits.
unsafe fn read_vertexes(data: &[u8]) -> (c_int, *mut vec2_t) {
    // SAFETY: see above
    unsafe {
        // Determine number of lumps:
        //  total lump length / vertex record length.
        let list = records(data, RAW_VERTEX);
        let count = list.len() as c_int;
        let array: *mut vec2_t = new_array(count);

        // Copy and convert vertex coordinates,
        // Internal representation is float.
        for (i, ml) in list.enumerate() {
            *array.add(i) = vec2_t {
                x: f32::from(ml.s16(0)),
                y: f32::from(ml.s16(2)),
            };
        }

        (count, array)
    }
}

unsafe fn LoadVertexes(lump: c_int) {
    // SAFETY: see above
    unsafe {
        let data = load_lump(lump, c"VERTEXES");

        (numvertexes, vertexes) = read_vertexes(&data);

        if numvertexes == 0 {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 vertexes.\n",
                level_name()
            ));
        }
    }
}

unsafe fn LoadV2Vertexes(data: &[u8]) {
    // SAFETY: see above
    unsafe {
        let list = records(data, RAW_V2_VERTEX);

        num_gl_vertexes = list.len() as c_int;
        gl_vertexes = new_array(num_gl_vertexes);

        // Copy and convert vertex coordinates,
        for (i, ml2) in list.enumerate() {
            *gl_vertexes.add(i) = vec2_t {
                x: ml2.s32(0) as f32 / 65536.0,
                y: ml2.s32(4) as f32 / 65536.0,
            };
        }
    }
}

unsafe fn LoadGLVertexes(lump: c_int) {
    // SAFETY: see above
    unsafe {
        let data = load_lump(lump, c"GL_VERT");

        match data.get(..4) {
            // Handle v2.0 of "GL Node" specs (fixed point vertices)
            Some(b"gNd2") => LoadV2Vertexes(&data[4..]),
            Some(b"gNd5") => {
                v5_nodes = true;
                LoadV2Vertexes(&data[4..]);
            }

            // check for non-compliant format
            Some(b"gNd4") => {
                I_Error("V4 Nodes not supported, please rebuild nodes with glBSP.\n");
            }

            _ => (num_gl_vertexes, gl_vertexes) = read_vertexes(&data),
        }
    }
}

unsafe fn SegCommonStuff(seg: *mut seg_t, linedef: c_int) {
    // SAFETY: see above
    unsafe {
        (*seg).frontsector = ptr::null_mut();
        (*seg).backsector = ptr::null_mut();

        if linedef == 0xFFFF {
            (*seg).miniseg = true;
            return;
        }

        // sanity check
        if linedef >= numlines {
            I_Error(&format!(
                "Bad GWA file: seg #{} has invalid linedef.\n",
                seg.offset_from(segs)
            ));
        }

        let ld = lines.add(linedef as usize);
        let side = (*seg).side as usize;

        (*seg).miniseg = false;
        (*seg).linedef = ld;

        let start = if side != 0 { (*ld).v2 } else { (*ld).v1 };

        (*seg).offset = R_PointToDist((*start).x, (*start).y, (*(*seg).v1).x, (*(*seg).v1).y);

        (*seg).sidedef = (*ld).side[side];

        if (*seg).sidedef.is_null() {
            I_Error(&format!(
                "Bad GWA file: missing side for seg #{}\n",
                seg.offset_from(segs)
            ));
        }

        (*seg).frontsector = (*(*seg).sidedef).sector;

        if (*ld).flags & MLF_TwoSided != 0 {
            let other = (*ld).side[side ^ 1];

            if !other.is_null() {
                (*seg).backsector = (*other).sector;
            }
        }
    }
}

/// A seg of both formats.
struct RawSeg {
    /// The number of the vertex, and if it is one of the GL vertices
    start: (c_uint, bool),
    end: (c_uint, bool),
    linedef: c_int,
    side: c_int,
    /// -1 if there is none
    partner: c_int,
}

/// The vertex with this number.
unsafe fn seg_vertex((num, is_gl): (c_uint, bool)) -> *mut vec2_t {
    // SAFETY: see above
    unsafe {
        if is_gl {
            SYS_ASSERT!(num < num_gl_vertexes as c_uint); // sanity check
            gl_vertexes.add(num as usize)
        } else {
            SYS_ASSERT!(num < numvertexes as c_uint); // sanity check
            vertexes.add(num as usize)
        }
    }
}

/// The common part of `LoadV3Segs` and `LoadGLSegs`.
unsafe fn add_segs(list: &[RawSeg]) {
    // SAFETY: see above
    unsafe {
        numsegs = list.len() as c_int;
        segs = new_array(numsegs);

        for (i, ml) in list.iter().enumerate() {
            let seg = segs.add(i);

            (*seg).v1 = seg_vertex(ml.start);
            (*seg).v2 = seg_vertex(ml.end);

            let (v1, v2) = (*(*seg).v1, *(*seg).v2);

            (*seg).angle = R_PointToAngle(v1.x, v1.y, v2.x, v2.y);
            (*seg).length = R_PointToDist(v1.x, v1.y, v2.x, v2.y);

            SYS_ASSERT!(ml.side <= 1);
            (*seg).side = ml.side;

            SegCommonStuff(seg, ml.linedef);

            (*seg).partner = if ml.partner == -1 {
                ptr::null_mut()
            } else {
                SYS_ASSERT!((0..numsegs).contains(&ml.partner)); // sanity check
                segs.add(ml.partner as usize)
            };

            // The following fields are filled out elsewhere:
            //     sub_next, front_sub, back_sub, frontsector, backsector.

            (*seg).sub_next = SEG_INVALID;
            (*seg).front_sub = SUB_INVALID;
            (*seg).back_sub = SUB_INVALID;
        }
    }
}

unsafe fn LoadV3Segs(data: &[u8]) {
    // SAFETY: see above
    unsafe {
        // check both V3 and V5 bits
        const VERTEX_V3_OR_V5: c_uint = SF_GL_VERTEX_V3 | SF_GL_VERTEX_V5;

        let vertex = |num: c_uint| (num & !VERTEX_V3_OR_V5, num & VERTEX_V3_OR_V5 != 0);

        let list: Vec<RawSeg> = records(data, RAW_V3_SEG)
            .map(|ml| RawSeg {
                start: vertex(ml.u32(0)),
                end: vertex(ml.u32(4)),
                linedef: c_int::from(ml.u16(8)),
                side: c_int::from(ml.u16(10) != 0),
                partner: ml.s32(12),
            })
            .collect();

        if list.is_empty() {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 gl-segs (v3).\n",
                level_name()
            ));
        }

        add_segs(&list);
    }
}

unsafe fn LoadGLSegs(lump: c_int) {
    // SAFETY: see above
    unsafe {
        let data = load_lump(lump, c"GL_SEGS");

        // Handle v3.0 of "GL Node" specs (new GL_SEGS format)
        if data.starts_with(b"gNd3") {
            LoadV3Segs(&data[4..]);
            return;
        }

        if v5_nodes {
            LoadV3Segs(&data);
            return;
        }

        let vertex = |num: u16| {
            let num = c_uint::from(num);
            (num & !SF_GL_VERTEX, num & SF_GL_VERTEX != 0)
        };

        let list: Vec<RawSeg> = records(&data, RAW_GL_SEG)
            .map(|ml| RawSeg {
                start: vertex(ml.u16(0)),
                end: vertex(ml.u16(2)),
                linedef: c_int::from(ml.u16(4)),
                side: c_int::from(ml.u16(6)),
                partner: if ml.u16(8) == 0xFFFF {
                    -1
                } else {
                    c_int::from(ml.u16(8))
                },
            })
            .collect();

        if list.is_empty() {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 gl-segs.\n",
                level_name()
            ));
        }

        add_segs(&list);
    }
}

/// The common part of `LoadV3Subsectors` and `LoadSubsectors`, with the number of segs
/// and the first one of each subsector.  The first one is -1 if it is invalid.
unsafe fn add_subsectors(list: &[(c_int, c_int)], version: &str) {
    // SAFETY: see above
    unsafe {
        numsubsectors = list.len() as c_int;
        subsectors = new_array(numsubsectors);

        for (i, &(countsegs, firstseg)) in list.iter().enumerate() {
            let ss = subsectors.add(i);

            // -AJA- 1999/09/23: New linked list for the segs of a subsector
            //       (part of true bsp rendering).
            let mut prevptr = &raw mut (*ss).segs;

            if countsegs <= 0
                || firstseg < 0
                || i64::from(firstseg) + i64::from(countsegs) > i64::from(numsegs)
            {
                I_Error(&format!(
                    "Bad WAD: level {} has invalid SSECTORS{version}.\n",
                    level_name()
                ));
            }

            (*ss).sector = ptr::null_mut();
            (*ss).thinglist = ptr::null_mut();

            // this is updated when the nodes are loaded
            (*ss).bbox = (&raw mut dummy_bbox).cast();

            for j in 0..countsegs {
                let cur = segs.add((firstseg + j) as usize);

                *prevptr = cur;
                prevptr = &raw mut (*cur).sub_next;

                (*cur).front_sub = ss;
                (*cur).back_sub = ptr::null_mut();

                if (*ss).sector.is_null() && !(*cur).miniseg {
                    (*ss).sector = (*(*cur).sidedef).sector;
                }
            }

            if (*ss).sector.is_null() {
                I_Error(&format!(
                    "Bad WAD: level {} has crazy SSECTORS{version}.\n",
                    level_name()
                ));
            }

            *prevptr = ptr::null_mut();

            // link subsector into parent sector's list.
            // order is not important, so add it to the head of the list.

            (*ss).sec_next = (*(*ss).sector).subsectors;
            (*(*ss).sector).subsectors = ss;
        }
    }
}

unsafe fn LoadV3Subsectors(data: &[u8]) {
    // SAFETY: see above
    unsafe {
        let list: Vec<(c_int, c_int)> = records(data, RAW_V3_SUBSEC)
            .map(|ms| (ms.s32(0), ms.s32(4)))
            .collect();

        if list.is_empty() {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 ssectors (v3).\n",
                level_name()
            ));
        }

        add_subsectors(&list, " (V3)");
    }
}

unsafe fn LoadSubsectors(lump: c_int, name: &CStr) {
    // SAFETY: see above
    unsafe {
        let data = load_lump(lump, name);

        // Handle v3.0 of "GL Node" specs (new GL_SSECT format)
        if data.starts_with(b"gNd3") {
            LoadV3Subsectors(&data[4..]);
            return;
        }

        if v5_nodes {
            LoadV3Subsectors(&data);
            return;
        }

        let list: Vec<(c_int, c_int)> = records(&data, RAW_SUBSEC)
            .map(|ms| {
                let first = ms.u16(2);
                (
                    c_int::from(ms.u16(0)),
                    if first == 0xFFFF {
                        -1
                    } else {
                        c_int::from(first)
                    },
                )
            })
            .collect();

        if list.is_empty() {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 ssectors.\n",
                level_name()
            ));
        }

        add_subsectors(&list, "");
    }
}

/// Called during P_LoadSectors to set the tag_next & tag_prev fields of
/// each sector_t, which keep all sectors with the same tag in a linked
/// list for faster handling.
///
/// -AJA- 1999/07/29: written.
unsafe fn GroupSectorTags(dest: *mut sector_t, seclist: *mut sector_t, numsecs: usize) {
    // SAFETY: see above
    unsafe {
        // NOTE: `numsecs' does not include the current sector.

        (*dest).tag_next = ptr::null_mut();
        (*dest).tag_prev = ptr::null_mut();

        for i in (0..numsecs).rev() {
            let src = seclist.add(i);

            if (*src).tag == (*dest).tag {
                (*src).tag_next = dest;
                (*dest).tag_prev = src;
                return;
            }
        }
    }
}

unsafe fn LoadSectors(lump: c_int) {
    // SAFETY: see above
    unsafe {
        let data = load_lump(lump, c"SECTORS");
        let list = records(&data, RAW_SECTOR);

        numsectors = list.len() as c_int;

        if numsectors == 0 {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 sectors.\n",
                level_name()
            ));
        }

        sectors = new_array(numsectors);

        mapsector_CRC = mapsector_CRC.AddBlock(&data);

        for (i, ms) in list.enumerate() {
            let ss = sectors.add(i);

            (*ss).f_h = f32::from(ms.s16(0));
            (*ss).c_h = f32::from(ms.s16(2));

            // return to wolfenstein?
            if bridge_goobers() != 0 {
                (*ss).f_h = 0.0;
                (*ss).c_h = if ms.s16(0) == ms.s16(2) { 0.0 } else { 128.0 };
            }

            (*ss).floor.translucency = VISIBLE;
            (*ss).floor.x_mat = vec2_t { x: 1.0, y: 0.0 };
            (*ss).floor.y_mat = vec2_t { x: 0.0, y: 1.0 };

            (*ss).ceil = (*ss).floor;

            (*ss).floor.image = W_ImageLookup(ms.name(4).as_ptr(), INS_Flat, 0);
            (*ss).ceil.image = W_ImageLookup(ms.name(12).as_ptr(), INS_Flat, 0);

            if (*ss).floor.image.is_null() {
                warn!("Bad Level: sector #{i} has missing floor texture.");
                (*ss).floor.image = W_ImageLookup(c"FLAT1".as_ptr(), INS_Flat, 0);
            }
            if (*ss).ceil.image.is_null() {
                warn!("Bad Level: sector #{i} has missing ceiling texture.");
                (*ss).ceil.image = (*ss).floor.image;
            }

            // convert negative tags to zero
            (*ss).tag = c_int::from(ms.s16(24)).max(0);

            let props = &raw mut (*ss).props;

            (*props).lightlevel = c_int::from(ms.s16(20));

            (*props).r#type = c_int::from(ms.s16(22)).max(0);
            (*props).special = P_LookupSectorType((*props).r#type);

            (*ss).exfloor_max = 0;

            (*props).colourmap = ptr::null();

            (*props).gravity = GRAVITY;
            (*props).friction = FRICTION;
            (*props).viscosity = VISCOSITY;
            (*props).drag = DRAG;

            (*ss).p = props;

            (*ss).sound_player = -1;

            // -AJA- 1999/07/29: Keep sectors with same tag in a list.
            GroupSectorTags(ss, sectors, i);
        }
    }
}

unsafe fn SetupRootNode() {
    // SAFETY: see above
    unsafe {
        if numnodes > 0 {
            root_node = numnodes as c_uint - 1;
        } else {
            root_node = NF_V5_SUBSECTOR;

            // compute bbox for the single subsector
            let mut bbox = [0.0; 4];
            M_ClearBox(&mut bbox);

            for i in 0..numsegs as usize {
                let seg = segs.add(i);

                M_AddToBox(&mut bbox, (*(*seg).v1).x, (*(*seg).v1).y);
                M_AddToBox(&mut bbox, (*(*seg).v2).x, (*(*seg).v2).y);
            }

            dummy_bbox = bbox;
        }
    }
}

/// `LoadV5Nodes` and the same part of `LoadNodes` in C++.
unsafe fn add_nodes(data: &[u8], is_v5: bool) {
    // SAFETY: see above
    unsafe {
        let list = records(data, if is_v5 { RAW_V5_NODE } else { RAW_NODE });

        // Note: zero numnodes is valid.
        numnodes = list.len() as c_int;
        nodes = new_array(numnodes + 1);

        for (i, mn) in list.enumerate() {
            let nd = nodes.add(i);

            (*nd).div = divline_t {
                x: f32::from(mn.s16(0)),
                y: f32::from(mn.s16(2)),
                dx: f32::from(mn.s16(4)),
                dy: f32::from(mn.s16(6)),
            };

            (*nd).div_len = R_PointToDist(0.0, 0.0, (*nd).div.dx, (*nd).div.dy);

            for j in 0..2 {
                let mut child = if is_v5 {
                    mn.u32(24 + j * 4)
                } else {
                    let child = c_uint::from(mn.u16(24 + j * 2));

                    // change to correct bit
                    if child & NF_SUBSECTOR != 0 {
                        NF_V5_SUBSECTOR | (child & !NF_SUBSECTOR)
                    } else {
                        child
                    }
                };

                let bbox = &raw mut (*nd).bbox[j];
                (*bbox)[BOXTOP] = f32::from(mn.s16(8 + j * 8));
                (*bbox)[BOXBOTTOM] = f32::from(mn.s16(10 + j * 8));
                (*bbox)[BOXLEFT] = f32::from(mn.s16(12 + j * 8));
                (*bbox)[BOXRIGHT] = f32::from(mn.s16(14 + j * 8));

                (*nd).children[j] = child;

                // update bbox pointers in subsector
                if child & NF_V5_SUBSECTOR != 0 {
                    child &= !NF_V5_SUBSECTOR;
                    SYS_ASSERT!(child < numsubsectors as c_uint);
                    (*subsectors.add(child as usize)).bbox = bbox.cast();
                } else {
                    SYS_ASSERT!(child < numnodes as c_uint);
                }
            }
        }

        SetupRootNode();
    }
}

unsafe fn LoadNodes(lump: c_int, name: &CStr) {
    // SAFETY: see above
    unsafe {
        add_nodes(&load_lump(lump, name), v5_nodes);
    }
}

fn UnknownThingWarning(r#type: c_int, x: f32, y: f32) {
    unknown_thing_map.with_borrow_mut(|map| {
        let count = map.entry(r#type).or_insert(0);

        if *count < 2 {
            warn!("Unknown thing type {type} at ({x:.0}, {y:.0})");
        } else if *count == 2 {
            warn!("More unknown things of type {type} found...");
        }

        *count += 1;
    });
}

/// A macro in C++.
unsafe fn DEATHMATCH() -> bool {
    // SAFETY: see above
    unsafe { deathmatch > 0 }
}

/// A macro in C++.
unsafe fn COOP_MATCH() -> bool {
    // SAFETY: see above
    unsafe { deathmatch == 0 && numplayers > 1 }
}

/// A macro in C++.
unsafe fn SP_MATCH() -> bool {
    // SAFETY: see above
    unsafe { deathmatch == 0 && numplayers <= 1 }
}

unsafe fn SpawnMapThing(
    info: *const mobjtype_c,
    (x, y, z): (f32, f32, f32),
    sec: *mut sector_t,
    angle: angle_t,
    options: c_int,
    tag: c_int,
) {
    // SAFETY: see above
    unsafe {
        let mut point = spawnpoint_t {
            x,
            y,
            z,
            angle,
            vertangle: 0,
            info,
            flags: 0,
            tag,
        };

        // -KM- 1999/01/31 Use playernum property.
        // count deathmatch start positions
        if (*info).playernum < 0 {
            G_AddDeathmatchStart(&point);
            return;
        }

        // check for players specially -jc-
        if (*info).playernum > 0 {
            // -AJA- 2009/10/07: Hub support
            let special = (*sec).props.special;
            if !special.is_null() && (*special).hub {
                if (*sec).tag <= 0 {
                    warn!("HUB_START in sector without tag @ ({x:.0} {y:.0})");
                }

                point.tag = (*sec).tag;

                G_AddHubStart(&point);
                return;
            }

            // -AJA- 2004/12/30: for duplicate players, the LAST one must
            //       be used (so levels with Voodoo dolls work properly).
            let prev = G_FindCoopPlayer((*info).playernum);

            if prev.is_null() {
                G_AddCoopStart(&point);
            } else {
                G_AddVoodooDoll(prev);

                // overwrite one in the Coop list with new location
                *prev = point;
            }
            return;
        }

        // check for apropriate skill level
        // -ES- 1999/04/13 Implemented Kester's Bugfix.
        // -AJA- 1999/10/21: Reworked again.
        if SP_MATCH() && options & MTF_NOT_SINGLE != 0 {
            return;
        }

        // -AJA- 1999/09/22: Boom compatibility flags.
        if COOP_MATCH() && options & MTF_NOT_COOP != 0 {
            return;
        }

        if DEATHMATCH() && options & MTF_NOT_DM != 0 {
            return;
        }

        let bit = match gameskill {
            sk_baby => 1,
            sk_nightmare => 4,
            skill => 1 << (skill - 1),
        };

        if options & bit == 0 {
            return;
        }

        // don't spawn keycards in deathmatch
        if DEATHMATCH() && (*info).flags & MF_NOTDMATCH != 0 {
            return;
        }

        // don't spawn any monsters if -nomonsters
        if level_flags.nomonsters && (*info).extendedflags & EF_MONSTER != 0 {
            return;
        }

        // -AJA- 1999/10/07: don't spawn extra things if -noextra.
        if !level_flags.have_extra && (*info).extendedflags & EF_EXTRA != 0 {
            return;
        }

        // spawn it now !
        // Use MobjCreateObject -ACB- 1998/08/06
        let mo = P_MobjCreateObject(x, y, z, info);

        (*mo).angle = angle;
        (*mo).spawnpoint = point;

        if !(*mo).state.is_null() && (*(*mo).state).tics > 1 {
            (*mo).tics = 1 + P_Random() % (*(*mo).state).tics;
        }

        if options & MTF_AMBUSH != 0 {
            (*mo).flags |= MF_AMBUSH;
            (*mo).spawnpoint.flags |= MF_AMBUSH;
        }

        // -AJA- 2000/09/22: MBF compatibility flag
        if options & MTF_FRIEND != 0 {
            (*mo).side = !0;
        }
    }
}

/// The definition of a thing and the sector at its place, or `None` after a warning
/// if the type is unknown.
unsafe fn find_thing(typenum: c_int, x: f32, y: f32) -> Option<(*const mobjtype_c, *mut sector_t)> {
    // SAFETY: see above
    unsafe {
        let objtype = bridge_mobjtype_by_number(typenum);

        // MOBJTYPE not found, don't crash out: JDS Compliance.
        // -ACB- 1998/07/21
        if objtype.is_null() {
            UnknownThingWarning(typenum, x, y);
            return None;
        }

        Some((objtype, (*R_PointInSubsector(x, y)).sector))
    }
}

/// The contents of `THINGS`, and the number of things.
unsafe fn load_things(lump: c_int, size: usize) -> Vec<u8> {
    // SAFETY: see above
    unsafe {
        unknown_thing_map.with_borrow_mut(HashMap::clear);

        let data = load_lump(lump, c"THINGS");
        let numthings = data.len() / size;

        if numthings == 0 {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 things.\n",
                level_name()
            ));
        }

        mapthing_CRC = mapthing_CRC.AddBlock(&data);
        mapthing_NUM = numthings as c_int;

        data
    }
}

unsafe fn LoadThings(lump: c_int) {
    // SAFETY: see above
    unsafe {
        let mut data = load_things(lump, RAW_THING);

        CheckEvilutionBug(&mut data);

        // -AJA- 2004/11/04: check the options in all things to see whether
        // we can use new option flags or not.  Same old wads put 1 bits in
        // unused locations (unusued for original Doom anyway).  The logic
        // here is based on PrBoom, but PrBoom checks each thing separately.

        let limit_options =
            records(&data, RAW_THING).any(|mt| c_int::from(mt.u16(8)) & MTF_RESERVED != 0);

        for mt in records(&data, RAW_THING) {
            let x = f32::from(mt.s16(0));
            let y = f32::from(mt.s16(2));
            let angle = FLOAT_2_ANG(f32::from(mt.s16(4)));
            let typenum = c_int::from(mt.u16(6));
            let mut options = c_int::from(mt.u16(8));

            if limit_options {
                options &= 0x001F;
            }

            let Some((objtype, sec)) = find_thing(typenum, x, y) else {
                continue;
            };

            let mut z = (*sec).f_h;

            if (*objtype).flags & MF_SPAWNCEILING != 0 {
                z = (*sec).c_h - (*objtype).height;
            }

            if options & MTF_RESERVED == 0 && options & MTF_EXFLOOR_MASK != 0 {
                let mut floor_num = (options & MTF_EXFLOOR_MASK) >> MTF_EXFLOOR_SHIFT;
                let mut ef = (*sec).bottom_ef;

                while !ef.is_null() {
                    z = (*ef).top_h;

                    floor_num -= 1;
                    if floor_num == 0 {
                        break;
                    }

                    ef = (*ef).higher;
                }
            }

            SpawnMapThing(objtype, (x, y, z), sec, angle, options, 0);
        }
    }
}

unsafe fn LoadHexenThings(lump: c_int) {
    // SAFETY: see above
    unsafe {
        // -AJA- 2001/08/04: wrote this, based on the Hexen specs.

        let data = load_things(lump, RAW_HEXEN_THING);

        for mt in records(&data, RAW_HEXEN_THING) {
            let x = f32::from(mt.s16(2));
            let y = f32::from(mt.s16(4));
            let mut z = f32::from(mt.s16(6));
            let angle = FLOAT_2_ANG(f32::from(mt.s16(8)));

            let tag = c_int::from(mt.s16(0));
            let typenum = c_int::from(mt.u16(10));
            let options = c_int::from(mt.u16(12)) & 0x000F;

            let Some((objtype, sec)) = find_thing(typenum, x, y) else {
                continue;
            };

            z += (*sec).f_h;

            if (*objtype).flags & MF_SPAWNCEILING != 0 {
                z = (*sec).c_h - (*objtype).height;
            }

            SpawnMapThing(objtype, (x, y, z), sec, angle, options, tag);
        }
    }
}

/// Returns the numbers of the sides, where -1 is none.
unsafe fn ComputeLinedefData(ld: *mut line_t, mut side0: c_int, mut side1: c_int) -> [c_int; 2] {
    // SAFETY: see above
    unsafe {
        let (v1, v2) = (*(*ld).v1, *(*ld).v2);

        (*ld).dx = v2.x - v1.x;
        (*ld).dy = v2.y - v1.y;

        (*ld).slopetype = if (*ld).dx == 0.0 {
            ST_VERTICAL
        } else if (*ld).dy == 0.0 {
            ST_HORIZONTAL
        } else if (*ld).dy / (*ld).dx > 0.0 {
            ST_POSITIVE
        } else {
            ST_NEGATIVE
        };

        (*ld).length = R_PointToDist(0.0, 0.0, (*ld).dx, (*ld).dy);

        (*ld).bbox[BOXLEFT] = v1.x.min(v2.x);
        (*ld).bbox[BOXRIGHT] = v1.x.max(v2.x);
        (*ld).bbox[BOXBOTTOM] = v1.y.min(v2.y);
        (*ld).bbox[BOXTOP] = v1.y.max(v2.y);

        if side0 == 0xFFFF {
            side0 = -1;
        }
        if side1 == 0xFFFF {
            side1 = -1;
        }

        // handle missing RIGHT sidedef (idea taken from MBF)
        if side0 == -1 {
            warn!(
                "Bad WAD: level {} linedef #{} is missing RIGHT side",
                level_name(),
                ld.offset_from(lines)
            );
            side0 = 0;
        }

        if (*ld).flags & MLF_TwoSided != 0 && side1 == -1 {
            warn!(
                "Bad WAD: level {} has linedef #{} marked TWOSIDED, but it has only one side.",
                level_name(),
                ld.offset_from(lines)
            );

            (*ld).flags &= !MLF_TwoSided;
        }

        numsides += if side1 == -1 { 1 } else { 2 };

        [side0, side1]
    }
}

/// The contents of `LINEDEFS`.  Makes room for the lines.
unsafe fn load_lines(lump: c_int, size: usize) -> Vec<u8> {
    // SAFETY: see above
    unsafe {
        let data = load_lump(lump, c"LINEDEFS");

        numlines = (data.len() / size) as c_int;

        if numlines == 0 {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 linedefs.\n",
                level_name()
            ));
        }

        lines = new_array(numlines);

        mapline_CRC = mapline_CRC.AddBlock(&data);

        data
    }
}

/// The vertex at the end of a line.
unsafe fn line_vertex(num: u16) -> *mut vec2_t {
    // SAFETY: see above
    unsafe {
        SYS_ASSERT!(c_int::from(num) < numvertexes);
        vertexes.add(usize::from(num))
    }
}

/// Returns the numbers of the sidedefs of the loaded linedefs.
/// There is two values for every line: side0 and side1.
unsafe fn LoadLineDefs(lump: c_int) -> Vec<[c_int; 2]> {
    // SAFETY: see above
    unsafe {
        // -AJA- New handling for sidedefs.  Since sidedefs can be "packed" in
        //       a wad (i.e. shared by several linedefs) we need to unpack
        //       them.  This is to prevent potential problems with scrollers,
        //       the CHANGE_TEX command in RTS, etc, and also to implement
        //       "wall tiles" properly.

        let data = load_lines(lump, RAW_LINEDEF);
        let mut temp_line_sides = Vec::new();

        for (i, mld) in records(&data, RAW_LINEDEF).enumerate() {
            let ld = lines.add(i);

            (*ld).flags = c_int::from(mld.u16(4));
            (*ld).tag = c_int::from(mld.s16(8)).max(0);
            (*ld).v1 = line_vertex(mld.u16(0));
            (*ld).v2 = line_vertex(mld.u16(2));

            (*ld).special = P_LookupLineType(c_int::from(mld.s16(6)).max(0));

            let side0 = c_int::from(mld.u16(10));
            let side1 = c_int::from(mld.u16(12));

            temp_line_sides.push(ComputeLinedefData(ld, side0, side1));

            // check for possible extrafloors, updating the exfloor_max count
            // for the sectors in question.

            if (*ld).tag != 0 && !(*ld).special.is_null() && (*(*ld).special).ef.r#type != 0 {
                for j in 0..numsectors as usize {
                    let sec = sectors.add(j);

                    if (*sec).tag != (*ld).tag {
                        continue;
                    }

                    (*sec).exfloor_max += 1;
                    numextrafloors += 1;
                }
            }
        }

        temp_line_sides
    }
}

/// See [`LoadLineDefs`].
unsafe fn LoadHexenLineDefs(lump: c_int) -> Vec<[c_int; 2]> {
    // SAFETY: see above
    unsafe {
        // -AJA- 2001/08/04: wrote this, based on the Hexen specs.

        let data = load_lines(lump, RAW_HEXEN_LINEDEF);
        let mut temp_line_sides = Vec::new();

        for (i, mld) in records(&data, RAW_HEXEN_LINEDEF).enumerate() {
            let ld = lines.add(i);

            (*ld).flags = c_int::from(mld.u16(4)) & 0x00FF;
            (*ld).tag = 0;
            (*ld).v1 = line_vertex(mld.u16(0));
            (*ld).v2 = line_vertex(mld.u16(2));

            // this ignores the activation bits -- oh well
            // As in C++, this is the first argument and not the type, see bug 50.
            let arg = c_int::from(mld.0[7]);
            (*ld).special = if arg == 0 {
                ptr::null()
            } else {
                bridge_linetype(1000 + arg)
            };

            let side0 = c_int::from(mld.u16(12));
            let side1 = c_int::from(mld.u16(14));

            temp_line_sides.push(ComputeLinedefData(ld, side0, side1));
        }

        temp_line_sides
    }
}

unsafe fn TransferMapSideDef(msd: Record, sd: *mut side_t, two_sided: bool) {
    // SAFETY: see above
    unsafe {
        let mut sec_num = c_int::from(msd.s16(28));

        (*sd).top.translucency = VISIBLE;
        (*sd).top.offset = vec2_t {
            x: f32::from(msd.s16(0)),
            y: f32::from(msd.s16(2)),
        };
        (*sd).top.x_mat = vec2_t { x: 1.0, y: 0.0 };
        (*sd).top.y_mat = vec2_t { x: 0.0, y: 1.0 };

        (*sd).middle = (*sd).top;
        (*sd).bottom = (*sd).top;

        if sec_num < 0 {
            warn!(
                "Level {} has sidedef with bad sector ref ({sec_num})",
                level_name()
            );
            sec_num = 0;
        }
        SYS_ASSERT!(sec_num < numsectors);
        let sec = sectors.add(sec_num as usize);
        (*sd).sector = sec;

        // handle air and water colourmaps with BOOM's [242] linetype
        let boom_image = |name: &[c_char; 9]| {
            let image = W_ImageLookup(name.as_ptr(), INS_Texture, 0);
            let cmap = bridge_colourmap(name.as_ptr());
            if !cmap.is_null() {
                (*sec).props.colourmap = cmap;
            }
            image
        };

        let mut buffer = msd.name(4);
        (*sd).top.image = W_ImageLookup(buffer.as_ptr(), INS_Texture, ILF_Null);

        if bridge_goobers() != 0 && (*sd).top.image.is_null() {
            buffer = msd.name(12);
            (*sd).top.image = W_ImageLookup(buffer.as_ptr(), INS_Texture, 0);
        }

        if (*sd).top.image.is_null() {
            (*sd).top.image = boom_image(&buffer);
        }

        buffer = msd.name(12);
        (*sd).bottom.image = W_ImageLookup(buffer.as_ptr(), INS_Texture, ILF_Null);

        if (*sd).bottom.image.is_null() {
            (*sd).bottom.image = boom_image(&buffer);
        }

        (*sd).middle.image = W_ImageLookup(msd.name(20).as_ptr(), INS_Texture, 0);

        if !(*sd).middle.image.is_null() && two_sided {
            (*sd).midmask_offset = (*sd).middle.offset.y;
            (*sd).middle.offset.y = 0.0;
        }

        // -AJA- 2005/01/13: DISABLED (see my log for explanation)
        //
        // -AJA- 2004/09/20: fix texture alignment for some rare cases
        //       where the texture height is non-POW2 (e.g. 64x72) and
        //       a negative Y offset was used.
        //
        // (turned off in C++: a negative offset got the height of the image added)
    }
}

unsafe fn LoadSideDefs(lump: c_int, temp_line_sides: &[[c_int; 2]]) {
    // SAFETY: see above
    unsafe {
        let data = load_lump(lump, c"SIDEDEFS");
        let list: Vec<Record> = records(&data, RAW_SIDEDEF).collect();
        let nummapsides = list.len() as c_int;

        if nummapsides == 0 {
            I_Error(&format!(
                "Bad WAD: level {} contains 0 sidedefs.\n",
                level_name()
            ));
        }

        sides = new_array(numsides);

        let mut sd = sides;

        for (i, &[mut side0, mut side1]) in temp_line_sides.iter().enumerate() {
            let ld = lines.add(i);

            SYS_ASSERT!(side0 != -1);

            if side0 >= nummapsides {
                warn!(
                    "Bad WAD: level {} linedef #{i} has bad RIGHT side.",
                    level_name()
                );
                side0 = nummapsides - 1;
            }

            if side1 != -1 && side1 >= nummapsides {
                warn!(
                    "Bad WAD: level {} linedef #{i} has bad LEFT side.",
                    level_name()
                );
                side1 = nummapsides - 1;
            }

            (*ld).side[0] = sd;
            TransferMapSideDef(list[side0 as usize], sd, side1 != -1);
            (*ld).frontsector = (*sd).sector;
            sd = sd.add(1);

            if side1 != -1 {
                (*ld).side[1] = sd;
                TransferMapSideDef(list[side1 as usize], sd, true);
                (*ld).backsector = (*sd).sector;
                sd = sd.add(1);
            }
        }

        SYS_ASSERT!(sd == sides.add(numsides as usize));
    }
}

/// This is done after loading sectors (which sets exfloor_max to 0)
/// and after loading linedefs (which increases it for each new
/// extrafloor).  So now we know the maximum number of extrafloors
/// that can ever be needed.
///
/// Note: this routine doesn't create any extrafloors (this is done
/// later when their linetypes are activated).
unsafe fn SetupExtrafloors() {
    // SAFETY: see above
    unsafe {
        if numextrafloors == 0 {
            return;
        }

        extrafloors = new_array(numextrafloors);

        let mut ef_index = 0;

        for i in 0..numsectors as usize {
            let ss = sectors.add(i);

            (*ss).exfloor_first = extrafloors.add(ef_index as usize);

            ef_index += c_int::from((*ss).exfloor_max);

            SYS_ASSERT!(ef_index <= numextrafloors);
        }

        SYS_ASSERT!(ef_index == numextrafloors);
    }
}

unsafe fn SetupSlidingDoors() {
    // SAFETY: see above
    unsafe {
        for i in 0..numlines as usize {
            let ld = lines.add(i);
            let special = (*ld).special;

            if special.is_null() || (*special).s.r#type == SLIDE_None {
                continue;
            }

            if (*ld).tag == 0 || (*special).r#type == line_manual {
                (*ld).slide_door = special;
            } else {
                for k in 0..numlines as usize {
                    let other = lines.add(k);

                    if (*other).tag != (*ld).tag || other == ld {
                        continue;
                    }

                    (*other).slide_door = special;
                }
            }
        }
    }
}

/// Computes how many vertical gaps we'll need.
unsafe fn SetupVertGaps() {
    // SAFETY: see above
    unsafe {
        let mut line_gaps = 0;
        let mut sect_sight_gaps = 0;

        for i in 0..numlines as usize {
            let ld = lines.add(i);

            (*ld).max_gaps = if (*ld).backsector.is_null() { 0 } else { 1 };

            // factor in extrafloors
            (*ld).max_gaps += (*(*ld).frontsector).exfloor_max;

            if !(*ld).backsector.is_null() {
                (*ld).max_gaps += (*(*ld).backsector).exfloor_max;
            }

            line_gaps += c_int::from((*ld).max_gaps);
        }

        for i in 0..numsectors as usize {
            let sec = sectors.add(i);

            (*sec).max_gaps = (*sec).exfloor_max + 1;

            sect_sight_gaps += c_int::from((*sec).max_gaps);
        }

        numvertgaps = line_gaps + sect_sight_gaps;

        // zero is now impossible
        SYS_ASSERT!(numvertgaps > 0);

        vertgaps = new_array(numvertgaps);

        let mut cur_gap = vertgaps;

        for i in 0..numlines as usize {
            let ld = lines.add(i);

            if (*ld).max_gaps == 0 {
                continue;
            }

            (*ld).gaps = cur_gap;
            cur_gap = cur_gap.add((*ld).max_gaps as usize);
        }

        SYS_ASSERT!(cur_gap == vertgaps.add(line_gaps as usize));

        for i in 0..numsectors as usize {
            let sec = sectors.add(i);

            (*sec).sight_gaps = cur_gap;
            cur_gap = cur_gap.add((*sec).max_gaps as usize);
        }

        SYS_ASSERT!(cur_gap == vertgaps.add(numvertgaps as usize));
    }
}

unsafe fn DetectDeepWaterTrick() {
    // SAFETY: see above
    unsafe {
        let mut self_subs = vec![0u8; numsubsectors as usize];
        let index = |sub: *mut subsector_t| sub.offset_from(subsectors) as usize;

        for i in 0..numsegs as usize {
            let seg = segs.add(i);

            if (*seg).miniseg {
                continue;
            }

            SYS_ASSERT!(!(*seg).front_sub.is_null());
            // a seg which is in no subsector
            SYS_ASSERT!((*seg).front_sub != SUB_INVALID);

            let ld = (*seg).linedef;
            let is_self = !(*ld).backsector.is_null() && (*ld).frontsector == (*ld).backsector;

            self_subs[index((*seg).front_sub)] |= if is_self { 1 } else { 2 };
        }

        let mut pass = 0;

        loop {
            pass += 1;

            let mut count = 0;

            for j in 0..numsubsectors as usize {
                let sub = subsectors.add(j);

                if self_subs[j] != 1 {
                    continue;
                }

                let mut Xseg: *mut seg_t = ptr::null_mut();
                let mut seg = (*sub).segs;

                while !seg.is_null() {
                    SYS_ASSERT!(!(*seg).back_sub.is_null());

                    if self_subs[index((*seg).back_sub)] & 2 != 0 && Xseg.is_null() {
                        Xseg = seg;
                    }

                    seg = (*seg).sub_next;
                }

                if !Xseg.is_null() {
                    let back = (*Xseg).back_sub;

                    (*sub).deep_ref = if (*back).deep_ref.is_null() {
                        (*back).sector
                    } else {
                        (*back).deep_ref
                    };

                    self_subs[j] = 3;

                    count += 1;
                }
            }

            if count == 0 || pass >= 100 {
                break;
            }
        }
    }
}

/// The lump `BLOCKMAP` is ignored.
unsafe fn DoBlockMap() {
    // SAFETY: see above
    unsafe {
        let first = *vertexes;
        let (mut min_x, mut min_y) = (first.x as c_int, first.y as c_int);
        let (mut max_x, mut max_y) = (min_x, min_y);

        for i in 1..numvertexes as usize {
            let v = *vertexes.add(i);

            min_x = min_x.min(v.x as c_int);
            min_y = min_y.min(v.y as c_int);
            max_x = max_x.max(v.x as c_int);
            max_y = max_y.max(v.y as c_int);
        }

        P_GenerateBlockMap(min_x, min_y, max_x, max_y);

        P_CreateThingBlockMap();
    }
}

/// Builds sector line lists and subsector sector numbers.
/// Finds block bounding boxes for sectors.
unsafe fn GroupLines() {
    // SAFETY: see above
    unsafe {
        // setup remaining seg information
        for i in 0..numsegs as usize {
            let seg = segs.add(i);

            // a seg which is in no subsector
            SYS_ASSERT!((*seg).front_sub != SUB_INVALID);

            if !(*seg).partner.is_null() {
                (*seg).back_sub = (*(*seg).partner).front_sub;
            }

            if (*seg).frontsector.is_null() {
                (*seg).frontsector = (*(*seg).front_sub).sector;
            }

            if (*seg).backsector.is_null() && !(*seg).back_sub.is_null() {
                // C++ did not check this
                SYS_ASSERT!((*seg).back_sub != SUB_INVALID);
                (*seg).backsector = (*(*seg).back_sub).sector;
            }
        }

        // count number of lines in each sector
        let mut total = 0;
        for i in 0..numlines as usize {
            let li = lines.add(i);

            total += 1;
            (*(*li).frontsector).linecount += 1;

            if !(*li).backsector.is_null() && (*li).backsector != (*li).frontsector {
                total += 1;
                (*(*li).backsector).linecount += 1;
            }
        }

        // build line tables for each sector
        let mut line_p: *mut *mut line_t = new_array(total);

        for i in 0..numsectors as usize {
            let sector = sectors.add(i);
            let mut bbox = [0.0; 4];

            M_ClearBox(&mut bbox);
            (*sector).lines = line_p;

            for j in 0..numlines as usize {
                let li = lines.add(j);

                if (*li).frontsector == sector || (*li).backsector == sector {
                    *line_p = li;
                    line_p = line_p.add(1);
                    M_AddToBox(&mut bbox, (*(*li).v1).x, (*(*li).v1).y);
                    M_AddToBox(&mut bbox, (*(*li).v2).x, (*(*li).v2).y);
                }
            }
            if line_p != (*sector).lines.add((*sector).linecount as usize) {
                I_Error("GroupLines: miscounted");
            }

            // set the degenmobj_t to the middle of the bounding box
            (*sector).sfx_origin.x = (bbox[BOXRIGHT] + bbox[BOXLEFT]) / 2.0;
            (*sector).sfx_origin.y = (bbox[BOXTOP] + bbox[BOXBOTTOM]) / 2.0;
            (*sector).sfx_origin.z = ((*sector).f_h + (*sector).c_h) / 2.0;
        }
    }
}

/// The index of a vertex of the level, or `None` for a GL vertex.
unsafe fn vertex_index(vertex: *const vec2_t) -> Option<usize> {
    // SAFETY: see above
    unsafe {
        let offset = vertex.addr().checked_sub(vertexes.addr())?;
        let index = offset / size_of::<vec2_t>();

        (index < numvertexes as usize).then_some(index)
    }
}

unsafe fn AddSectorToVertices(
    branches: &[Option<usize>],
    seclists: *mut vertex_seclist_t,
    ld: *const line_t,
    sec: *const sector_t,
) {
    // SAFETY: see above
    unsafe {
        if sec.is_null() {
            return;
        }

        let sec_idx = sec.offset_from(sectors) as u16;

        for v in [(*ld).v1, (*ld).v2] {
            let v_idx = vertex_index(v);

            SYS_ASSERT!(v_idx.is_some());

            let Some(branch) = v_idx.and_then(|v_idx| branches[v_idx]) else {
                continue;
            };

            let L = &mut *seclists.add(branch);
            let num = usize::from(L.num);

            if num >= SECLIST_MAX {
                continue;
            }

            if L.sec[..num].contains(&sec_idx) {
                continue; // already in there
            }

            L.sec[num] = sec_idx;
            L.num += 1;
        }
    }
}

unsafe fn CreateVertexSeclists() {
    // SAFETY: see above
    unsafe {
        // step 1: determine number of linedef branches at each vertex
        let mut counts = vec![0; numvertexes as usize];

        for i in 0..numlines as usize {
            let ld = lines.add(i);

            for v in [(*ld).v1, (*ld).v2] {
                let v_idx = vertex_index(v);

                SYS_ASSERT!(v_idx.is_some());
                counts[v_idx.unwrap_or(0)] += 1;
            }
        }

        // step 2: count how many vertices have 3 or more branches,
        //         and simultaneously give them index numbers.
        let mut num_triples = 0;

        let branches: Vec<Option<usize>> = counts
            .into_iter()
            .map(|count| {
                (count >= 3).then(|| {
                    num_triples += 1;
                    num_triples - 1
                })
            })
            .collect();

        if num_triples == 0 {
            return;
        }

        // step 3: create a vertex_seclist for those multi-branches
        let seclists: *mut vertex_seclist_t = new_array(num_triples as c_int);

        debug!(
            "Created {num_triples} seclists from {} vertices ({:.1}%)",
            branches.len(),
            (num_triples * 100) as f32 / branches.len() as f32
        );

        // multiple passes for each linedef:
        //   pass #1 takes care of normal sectors
        //   pass #2 handles any extrafloors
        //
        // Rationale: normal sectors are more important, hence they
        //            should be allocated to the limited slots first.

        for i in 0..numlines as usize {
            let ld = lines.add(i);

            for sec in [(*ld).frontsector, (*ld).backsector] {
                AddSectorToVertices(&branches, seclists, ld, sec);
            }
        }

        for i in 0..numlines as usize {
            let ld = lines.add(i);

            for sec in [(*ld).frontsector, (*ld).backsector] {
                if sec.is_null() {
                    continue;
                }

                for first in [(*sec).bottom_ef, (*sec).bottom_liq] {
                    let mut ef = first;

                    while !ef.is_null() {
                        let sec = (*(*ef).ef_line).frontsector;
                        AddSectorToVertices(&branches, seclists, ld, sec);
                        ef = (*ef).higher;
                    }
                }
            }
        }

        // step 4: finally, update the segs that touch those vertices
        for i in 0..numsegs as usize {
            let sg = segs.add(i);

            for (vert, v) in [(*sg).v1, (*sg).v2].into_iter().enumerate() {
                // skip GL vertices
                if let Some(branch) = vertex_index(v).and_then(|v_idx| branches[v_idx]) {
                    (*sg).nb_sec[vert] = seclists.add(branch);
                }
            }
        }
    }
}

unsafe fn P_RemoveSectorStuff() {
    // SAFETY: see above
    unsafe {
        for i in 0..numsectors as usize {
            let sec = sectors.add(i);

            P_FreeSectorTouchNodes(sec);

            // Might still be playing a sound.
            S_StopFX(&raw mut (*sec).sfx_origin);
        }
    }
}

unsafe fn ShutdownLevel() {
    // SAFETY: see above
    unsafe {
        // Destroys everything on the level.

        level_active = false;

        P_RemoveItemsInQue();

        P_RemoveSectorStuff();

        S_StopLevelFX();

        P_DestroyAllForces();
        P_DestroyAllLights();
        P_DestroyAllPlanes();
        P_DestroyAllSliders();
        P_FreeShootSpots();
        P_DestroyAllAmbientSFX();

        DDF_BoomClearGenTypes();

        for (array, layout) in LEVEL_ARRAYS.take() {
            dealloc(array, layout);
        }

        segs = ptr::null_mut();
        nodes = ptr::null_mut();
        vertexes = ptr::null_mut();
        sides = ptr::null_mut();
        lines = ptr::null_mut();
        sectors = ptr::null_mut();
        subsectors = ptr::null_mut();

        gl_vertexes = ptr::null_mut();
        extrafloors = ptr::null_mut();
        vertgaps = ptr::null_mut();

        P_DestroyBlockMap();
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SetupLevel() {
    // SAFETY: see above
    unsafe {
        // Sets up the current level using the skill passed and the
        // information in currmap.
        //
        // -ACB- 1998/08/09 Use currmap to ref lump and par time

        if level_active {
            ShutdownLevel();
        }

        // -ACB- 1998/08/27 NULL the head pointers for the linked lists....
        itemquehead = ptr::null_mut();
        mobjlisthead = ptr::null_mut();

        let name = CStr::from_ptr(bridge_currmap_lump());
        let lumpnum = W_GetNumForName2(name.as_ptr());

        // -AJA- 1999/12/20: Support for "GL-Friendly Nodes".
        // The name of a level has no zero inside
        let gl_lumpname = CString::new([b"GL_", name.to_bytes()].concat()).unwrap_or_default();
        let mut gl_lumpnum = W_CheckNumForName2(gl_lumpname.as_ptr());

        // ignore GL info if the level marker occurs _before_ the normal
        // level marker.
        if gl_lumpnum >= 0 && gl_lumpnum < lumpnum {
            gl_lumpnum = -1;
        }

        // shouldn't happen
        if gl_lumpnum < 0 {
            I_Error("Internal error: missing GL-Nodes.\n");
        }

        // clear CRC values
        mapsector_CRC = crc32_c::new();
        mapline_CRC = crc32_c::new();
        mapthing_CRC = crc32_c::new();

        v5_nodes = false;

        // check if the level is for Hexen
        let hexen_level = W_VerifyLumpName(lumpnum + ML_BEHAVIOR, c"BEHAVIOR".as_ptr());

        if hexen_level {
            debug!("Detected Hexen level.");
        }

        // note: most of this ordering is important
        // 23-6-98 KM, eg, Sectors must be loaded before sidedefs,
        // Vertexes must be loaded before LineDefs,
        // LineDefs + Vertexes must be loaded before BlockMap,
        // Sectors must be loaded before Segs

        numsides = 0;
        numextrafloors = 0;
        numvertgaps = 0;

        LoadVertexes(lumpnum + ML_VERTEXES);
        LoadSectors(lumpnum + ML_SECTORS);

        let temp_line_sides = if hexen_level {
            LoadHexenLineDefs(lumpnum + ML_LINEDEFS)
        } else {
            LoadLineDefs(lumpnum + ML_LINEDEFS)
        };

        LoadSideDefs(lumpnum + ML_SIDEDEFS, &temp_line_sides);

        SetupExtrafloors();
        SetupSlidingDoors();
        SetupVertGaps();

        LoadGLVertexes(gl_lumpnum + ML_GL_VERT);
        LoadGLSegs(gl_lumpnum + ML_GL_SEGS);
        LoadSubsectors(gl_lumpnum + ML_GL_SSECT, c"GL_SSECT");
        LoadNodes(gl_lumpnum + ML_GL_NODES, c"GL_NODES");

        // REJECT is ignored

        DoBlockMap();

        GroupLines();

        DetectDeepWaterTrick();

        R_ComputeSkyHeights();

        // compute sector and line gaps
        for j in 0..numsectors as usize {
            P_RecomputeGapsAroundSector(sectors.add(j));
        }

        G_ClearBodyQueue();

        // set up world state
        // (must be before loading things to create Extrafloors)
        P_SpawnSpecials1();

        // -AJA- 1999/10/21: Clear out player starts (ready to load).
        G_ClearPlayerStarts();

        if hexen_level {
            LoadHexenThings(lumpnum + ML_THINGS);
        } else {
            LoadThings(lumpnum + ML_THINGS);
        }

        CreateVertexSeclists();

        P_SpawnSpecials2(bridge_currmap_autotag());

        AM_InitLevel();

        RGL_UpdateSkyBoxTextures();

        // preload graphics
        if precache {
            W_PrecacheLevel();
        }

        // setup categories based on game mode (SP/COOP/DM)
        S_ChangeChannelNum();

        // FIXME: cache sounds (esp. for player)

        S_ChangeMusic(bridge_currmap_music(), true); // start level music

        level_active = true;
    }
}

/// Called by startup code.
///
/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_Init() {
    // SAFETY: see above
    unsafe {
        E_ProgressMessage(bridge_language(c"PlayState".as_ptr()));

        // There should not yet exist a player
        SYS_ASSERT!(numplayers == 0);

        G_ClearPlayerStarts();
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_LookupLineType(num: c_int) -> *mut linetype_c {
    // SAFETY: see above
    unsafe {
        if num <= 0 {
            return ptr::null_mut();
        }

        let def = bridge_linetype(num);

        // DDF types always override
        if !def.is_null() {
            return def;
        }

        if DDF_IsBoomLineType(num) {
            return DDF_BoomGetGenLine(num);
        }

        warn!("P_LookupLineType(): Unknown linedef type {num}");

        bridge_linetype(0) // template line
    }
}

/// # Safety
///
/// See the top of this file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_LookupSectorType(num: c_int) -> *mut sectortype_c {
    // SAFETY: see above
    unsafe {
        if num <= 0 {
            return ptr::null_mut();
        }

        let def = bridge_sectortype(num);

        // DDF types always override
        if !def.is_null() {
            return def;
        }

        if level_flags.edge_compat && num < 100 {
            let def = bridge_sectortype(4400 + num);
            if !def.is_null() {
                return def;
            }
        }

        if DDF_IsBoomSectorType(num) {
            return DDF_BoomGetGenSector(num);
        }

        warn!("P_LookupSectorType(): Unknown sector type {num}");

        bridge_sectortype(0) // template sector
    }
}
