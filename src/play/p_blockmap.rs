//! EDGE Blockmap utility functions
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_blockmap.cc`.  The statistics about touch nodes,
//! which were only for developers, are left out.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{c_int, c_uint, c_void};
use std::ptr;

use log::debug;

use crate::bridge::I_Error;
use crate::m_bbox::{BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP};
use crate::play::constants::NF_V5_SUBSECTOR;
use crate::play::cpp::{MakeDLightShader, MakePlaneGlow};
use crate::play::ddf::thing::{
    DLITE_None, GLOW_Ceiling, GLOW_Floor, GLOW_None, MF_NOBLOCKMAP, MF_NOSECTOR,
};
use crate::play::p_maputl::{P_BoxOnDivLineSide, P_PointOnDivlineSide};
use crate::play::p_mobj::mobj_t;
use crate::play::p_setup::{lines, nodes, numlines, subsectors};
use crate::play::r_defs::{divline_t, line_t, sector_t, touch_node_t};
use crate::play::r_misc::{R_PointGetProps, R_PointInSubsector, root_node, validcount};
use crate::play::std_sort::std_sort;
use crate::play::{SYS_ASSERT, layout};

// mapblocks are used to check movement
// against lines and things
pub const BLOCKMAP_UNIT: c_int = 128;
pub const LIGHTMAP_UNIT: c_int = 512;

pub const PT_ADDLINES: c_int = 1;
pub const PT_ADDTHINGS: c_int = 2;

/// What a trace hits, from `cpp/src/p_blockmap.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct intercept_t {
    /// along trace line
    pub frac: f32,

    // one of these will be NULL
    pub thing: *mut mobj_t,
    pub line: *mut line_t,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(intercept_t: 24 {
    frac: 0,
    thing: 8,
    line: 16,
});

// BLOCKMAP
//
// Created from axis aligned bounding box
// of the map, a rectangular array of
// blocks of size ...
// Used to speed up collision detection
// by spatial subdivision in 2D.
//
// Blockmap size.
// 23-6-98 KM Promotion of short * to int *

/// size in mapblocks
#[unsafe(no_mangle)]
pub static mut bmap_width: c_int = 0;
#[unsafe(no_mangle)]
pub static mut bmap_height: c_int = 0;

/// origin of block map
#[unsafe(no_mangle)]
pub static mut bmap_orgx: f32 = 0.0;
#[unsafe(no_mangle)]
pub static mut bmap_orgy: f32 = 0.0;

type linedef_set_t = Vec<*mut line_t>;

static mut bmap_lines: *mut linedef_set_t = ptr::null_mut();

/// for thing chains
#[unsafe(no_mangle)]
pub static mut bmap_things: *mut *mut mobj_t = ptr::null_mut();

// for dynamic lights
static mut dlmap_width: c_int = 0;
static mut dlmap_height: c_int = 0;

static mut dlmap_things: *mut *mut mobj_t = ptr::null_mut();

/// The numbers of elements of the three arrays, to free them.
static mut array_sizes: [usize; 3] = [0; 3];

fn new_array<T: Clone>(size: usize, value: T) -> *mut T {
    Box::into_raw(vec![value; size].into_boxed_slice()).cast()
}

/// # Safety
///
/// The array must be null, or come from `new_array` with the same size.
unsafe fn delete_array<T>(array: *mut T, size: usize) {
    if !array.is_null() {
        // SAFETY: see above
        drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(array, size)) });
    }
}

/// # Safety
///
/// Only the main thread may call it, as all functions here.
pub unsafe fn BLOCKMAP_GET_X(x: f32) -> c_int {
    // SAFETY: see above
    unsafe { (x - bmap_orgx) as c_int / BLOCKMAP_UNIT }
}

/// # Safety
///
/// As [`BLOCKMAP_GET_X`].
pub unsafe fn BLOCKMAP_GET_Y(y: f32) -> c_int {
    // SAFETY: see above
    unsafe { (y - bmap_orgy) as c_int / BLOCKMAP_UNIT }
}

/// # Safety
///
/// As [`BLOCKMAP_GET_X`].
unsafe fn LIGHTMAP_GET_X(x: f32) -> c_int {
    // SAFETY: see above
    unsafe { (x - bmap_orgx) as c_int / LIGHTMAP_UNIT }
}

/// # Safety
///
/// As [`BLOCKMAP_GET_X`].
unsafe fn LIGHTMAP_GET_Y(y: f32) -> c_int {
    // SAFETY: see above
    unsafe { (y - bmap_orgy) as c_int / LIGHTMAP_UNIT }
}

/// The place for the things of the block at this position.  `None` if it is off
/// the map.
///
/// # Safety
///
/// The level must be loaded.
unsafe fn block_of_things(x: f32, y: f32) -> Option<*mut *mut mobj_t> {
    // SAFETY: see above
    unsafe {
        let blockx = BLOCKMAP_GET_X(x);
        let blocky = BLOCKMAP_GET_Y(y);

        let inside = (0..bmap_width).contains(&blockx) && (0..bmap_height).contains(&blocky);
        inside.then(|| bmap_things.add((blocky * bmap_width + blockx) as usize))
    }
}

/// As [`block_of_things`], for dynamic lights.
///
/// # Safety
///
/// The level must be loaded.
unsafe fn block_of_lights(x: f32, y: f32) -> Option<*mut *mut mobj_t> {
    // SAFETY: see above
    unsafe {
        let blockx = LIGHTMAP_GET_X(x);
        let blocky = LIGHTMAP_GET_Y(y);

        let inside = (0..dlmap_width).contains(&blockx) && (0..dlmap_height).contains(&blocky);
        inside.then(|| dlmap_things.add((blocky * dlmap_width + blockx) as usize))
    }
}

/// # Safety
///
/// `P_GenerateBlockMap` must have been called for the level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CreateThingBlockMap() {
    // SAFETY: only the main thread uses these variables
    unsafe {
        let total = (bmap_width * bmap_height) as usize;
        bmap_things = new_array(total, ptr::null_mut());

        // compute size of dynamic light blockmap
        dlmap_width = (bmap_width * BLOCKMAP_UNIT + LIGHTMAP_UNIT - 1) / LIGHTMAP_UNIT;
        dlmap_height = (bmap_height * BLOCKMAP_UNIT + LIGHTMAP_UNIT - 1) / LIGHTMAP_UNIT;

        let (width, height) = (bmap_width, bmap_height);
        let (dl_width, dl_height) = (dlmap_width, dlmap_height);
        debug!("Blockmap size: {width}x{height} --> Lightmap size: {dl_width}x{dl_height}");

        let dl_total = (dlmap_width * dlmap_height) as usize;
        dlmap_things = new_array(dl_total, ptr::null_mut());

        array_sizes[1] = total;
        array_sizes[2] = dl_total;
    }
}

/// C++ did not free the lists of lines, only the array of them.
///
/// # Safety
///
/// No object may be in the blockmap any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_DestroyBlockMap() {
    // SAFETY: only the main thread uses these variables
    unsafe {
        delete_array(bmap_lines, array_sizes[0]);
        bmap_lines = ptr::null_mut();
        delete_array(bmap_things, array_sizes[1]);
        bmap_things = ptr::null_mut();

        delete_array(dlmap_things, array_sizes[2]);
        dlmap_things = ptr::null_mut();
    }
}

//--------------------------------------------------------------------------
//
//  THING POSITION SETTING
//

// quick-alloc list
// FIXME: incorporate into FlushCaches
static mut free_touch_nodes: *mut touch_node_t = ptr::null_mut();

// The functions below have the same condition.
//
// # Safety
//
// All nodes, objects and sectors must exist.

unsafe fn TouchNodeAlloc() -> *mut touch_node_t {
    // SAFETY: see above
    unsafe {
        if !free_touch_nodes.is_null() {
            let tn = free_touch_nodes;
            free_touch_nodes = (*tn).mo_next;
            return tn;
        }
    }
    Box::into_raw(Box::new(touch_node_t {
        mo: ptr::null_mut(),
        mo_next: ptr::null_mut(),
        mo_prev: ptr::null_mut(),
        sec: ptr::null_mut(),
        sec_next: ptr::null_mut(),
        sec_prev: ptr::null_mut(),
    }))
}

unsafe fn TouchNodeFree(tn: *mut touch_node_t) {
    // SAFETY: see above
    unsafe {
        // PREV field is ignored in quick-alloc list
        (*tn).mo_next = free_touch_nodes;
        free_touch_nodes = tn;
    }
}

unsafe fn TouchNodeLinkIntoSector(tn: *mut touch_node_t, sec: *mut sector_t) {
    // SAFETY: see above
    unsafe {
        (*tn).sec = sec;

        (*tn).sec_next = (*sec).touch_things;
        (*tn).sec_prev = ptr::null_mut();

        if !(*tn).sec_next.is_null() {
            (*(*tn).sec_next).sec_prev = tn;
        }

        (*sec).touch_things = tn;
    }
}

unsafe fn TouchNodeLinkIntoThing(tn: *mut touch_node_t, mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        (*tn).mo = mo;

        (*tn).mo_next = (*mo).touch_sectors;
        (*tn).mo_prev = ptr::null_mut();

        if !(*tn).mo_next.is_null() {
            (*(*tn).mo_next).mo_prev = tn;
        }

        (*mo).touch_sectors = tn;
    }
}

unsafe fn TouchNodeUnlinkFromSector(tn: *mut touch_node_t) {
    // SAFETY: see above
    unsafe {
        if !(*tn).sec_next.is_null() {
            (*(*tn).sec_next).sec_prev = (*tn).sec_prev;
        }

        if !(*tn).sec_prev.is_null() {
            (*(*tn).sec_prev).sec_next = (*tn).sec_next;
        } else {
            (*(*tn).sec).touch_things = (*tn).sec_next;
        }
    }
}

/// C++ gave the object and the box in a `setposbsp_t`.
///
/// # Safety
///
/// The object must exist, and the level must be loaded.
unsafe fn SetPositionBSP(thing: *mut mobj_t, bbox: &[f32; 4], nodenum: c_uint) {
    let mut nodenum = nodenum;

    // SAFETY: see above
    unsafe {
        while nodenum & NF_V5_SUBSECTOR == 0 {
            let nd = nodes.add(nodenum as usize);

            let mut side = P_BoxOnDivLineSide(bbox, &(*nd).div);

            // if box touches partition line, we must traverse both sides
            if side == -1 {
                SetPositionBSP(thing, bbox, (*nd).children[0]);
                side = 1;
            }

            SYS_ASSERT!(side == 0 || side == 1);

            nodenum = (*nd).children[side as usize];
        }

        // reached a leaf of the BSP.  Need to check BBOX against all
        // linedef segs.  This is because we can get false positives, since
        // we don't actually split the thing's BBOX when it intersects with
        // a partition line.

        let sub = subsectors.add((nodenum & !NF_V5_SUBSECTOR) as usize);

        let mut seg = (*sub).segs;
        while !seg.is_null() {
            if !(*seg).miniseg {
                let (v1, v2) = (*(*seg).v1, *(*seg).v2);
                let div = divline_t {
                    x: v1.x,
                    y: v1.y,
                    dx: v2.x - v1.x,
                    dy: v2.y - v1.y,
                };

                if P_BoxOnDivLineSide(bbox, &div) == 1 {
                    return;
                }
            }
            seg = (*seg).sub_next;
        }

        // Perform linkage...

        let sec = (*sub).sector;

        let mut tn = (*thing).touch_sectors;
        while !tn.is_null() {
            if (*tn).mo.is_null() {
                // found unused touch node.  We reuse it.
                (*tn).mo = thing;

                if (*tn).sec != sec {
                    TouchNodeUnlinkFromSector(tn);
                    TouchNodeLinkIntoSector(tn, sec);
                }

                return;
            }

            SYS_ASSERT!((*tn).mo == thing);

            // sector already present ?
            if (*tn).sec == sec {
                return;
            }
            tn = (*tn).mo_next;
        }

        // need to allocate a new touch node
        let tn = TouchNodeAlloc();

        TouchNodeLinkIntoThing(tn, thing);
        TouchNodeLinkIntoSector(tn, sec);
    }
}

/// Does the object have a dynamic light, and is it a glow of the floor or the
/// ceiling?
///
/// # Safety
///
/// The object must exist.
unsafe fn light_kind(mo: *const mobj_t) -> (bool, bool) {
    // SAFETY: see above
    unsafe {
        let info = (*mo).info;
        if info.is_null() || (*info).dlight[0].r#type == DLITE_None {
            return (false, false);
        }
        let is_glow = (*info).glow_type != GLOW_None;
        (!is_glow, is_glow)
    }
}

/// Unlinks a thing from block map and subsector.
/// On each position change, BLOCKMAP and other
/// lookups maintaining lists ot things inside
/// these structures need to be updated.
///
/// -ES- 1999/12/04 Better error checking: Clear prev/next fields.
/// This catches errors which can occur if the position is unset twice.
///
/// # Safety
///
/// The object must exist, and the level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_UnsetThingPosition(mo: *mut mobj_t) {
    // SAFETY: see above, and so do all objects in the lists
    unsafe {
        // unlink from subsector
        if (*mo).flags & MF_NOSECTOR == 0 {
            // (inert things don't need to be in subsector list)

            if !(*mo).snext.is_null() {
                SYS_ASSERT!((*(*mo).snext).sprev == mo);

                (*(*mo).snext).sprev = (*mo).sprev;
            }

            if !(*mo).sprev.is_null() {
                SYS_ASSERT!((*(*mo).sprev).snext == mo);

                (*(*mo).sprev).snext = (*mo).snext;
            } else {
                SYS_ASSERT!((*(*mo).subsector).thinglist == mo);

                (*(*mo).subsector).thinglist = (*mo).snext;
            }

            (*mo).snext = ptr::null_mut();
            (*mo).sprev = ptr::null_mut();
        }

        // unlink from touching list.
        // NOTE: lazy unlinking -- see notes in r_defs.h
        //
        let mut tn = (*mo).touch_sectors;
        while !tn.is_null() {
            (*tn).mo = ptr::null_mut();
            tn = (*tn).mo_next;
        }

        // unlink from blockmap
        if (*mo).flags & MF_NOBLOCKMAP == 0 {
            // inert things don't need to be in blockmap
            if !(*mo).bnext.is_null() {
                SYS_ASSERT!((*(*mo).bnext).bprev == mo);

                (*(*mo).bnext).bprev = (*mo).bprev;
            }

            if !(*mo).bprev.is_null() {
                SYS_ASSERT!((*(*mo).bprev).bnext == mo);

                (*(*mo).bprev).bnext = (*mo).bnext;
            } else if let Some(block) = block_of_things((*mo).x, (*mo).y) {
                SYS_ASSERT!(*block == mo);

                *block = (*mo).bnext;
            }

            (*mo).bprev = ptr::null_mut();
            (*mo).bnext = ptr::null_mut();
        }

        let (is_dynamic, is_glow) = light_kind(mo);

        // unlink from dynamic light blockmap, or from sector glow list
        if is_dynamic || is_glow {
            if !(*mo).dlnext.is_null() {
                SYS_ASSERT!((*(*mo).dlnext).dlprev == mo);

                (*(*mo).dlnext).dlprev = (*mo).dlprev;
            }

            if !(*mo).dlprev.is_null() {
                SYS_ASSERT!((*(*mo).dlprev).dlnext == mo);

                (*(*mo).dlprev).dlnext = (*mo).dlnext;
            } else if is_glow {
                let sec = (*(*mo).subsector).sector;

                SYS_ASSERT!((*sec).glow_things == mo);

                (*sec).glow_things = (*mo).dlnext;
            } else if let Some(block) = block_of_lights((*mo).x, (*mo).y) {
                SYS_ASSERT!(*block == mo);
                *block = (*mo).dlnext;
            }

            (*mo).dlprev = ptr::null_mut();
            (*mo).dlnext = ptr::null_mut();
        }
    }
}

/// Call when the thing is about to be removed for good.
///
/// # Safety
///
/// As [`P_UnsetThingPosition`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_UnsetThingFinally(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        P_UnsetThingPosition(mo);

        // clear out touch nodes

        while !(*mo).touch_sectors.is_null() {
            let tn = (*mo).touch_sectors;
            (*mo).touch_sectors = (*tn).mo_next;

            TouchNodeUnlinkFromSector(tn);
            TouchNodeFree(tn);
        }
    }
}

/// Links a thing into both a block and a subsector
/// based on it's x y.
///
/// # Safety
///
/// The object must exist, and the level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SetThingPosition(mo: *mut mobj_t) {
    // SAFETY: see above
    unsafe {
        // -ES- 1999/12/04 The position must be unset before it's set again.
        if !(*mo).snext.is_null()
            || !(*mo).sprev.is_null()
            || !(*mo).bnext.is_null()
            || !(*mo).bprev.is_null()
        {
            I_Error("INTERNAL ERROR: Double P_SetThingPosition call.");
        }

        SYS_ASSERT!((*mo).dlnext.is_null() && (*mo).dlprev.is_null());

        // link into subsector
        let ss = R_PointInSubsector((*mo).x, (*mo).y);
        (*mo).subsector = ss;

        // determine properties
        (*mo).props = R_PointGetProps(ss, (*mo).z + (*mo).height / 2.0);

        if (*mo).flags & MF_NOSECTOR == 0 {
            (*mo).snext = (*ss).thinglist;
            (*mo).sprev = ptr::null_mut();

            if !(*ss).thinglist.is_null() {
                (*(*ss).thinglist).sprev = mo;
            }

            (*ss).thinglist = mo;
        }

        // link into touching list

        let mut bbox = [0.0; 4];
        bbox[BOXLEFT] = (*mo).x - (*mo).radius;
        bbox[BOXRIGHT] = (*mo).x + (*mo).radius;
        bbox[BOXBOTTOM] = (*mo).y - (*mo).radius;
        bbox[BOXTOP] = (*mo).y + (*mo).radius;

        SetPositionBSP(mo, &bbox, root_node);

        // handle any left-over unused touch nodes

        let mut tn = (*mo).touch_sectors;
        while !tn.is_null() && !(*tn).mo.is_null() {
            tn = (*tn).mo_next;
        }

        if !tn.is_null() {
            if !(*tn).mo_prev.is_null() {
                (*(*tn).mo_prev).mo_next = ptr::null_mut();
            } else {
                (*mo).touch_sectors = ptr::null_mut();
            }

            while !tn.is_null() {
                let cur = tn;
                tn = (*tn).mo_next;

                SYS_ASSERT!((*cur).mo.is_null());

                TouchNodeUnlinkFromSector(cur);
                TouchNodeFree(cur);
            }
        }

        // link into blockmap
        if (*mo).flags & MF_NOBLOCKMAP == 0 {
            (*mo).bprev = ptr::null_mut();
            (*mo).bnext = ptr::null_mut();

            // otherwise the thing is off the map
            if let Some(block) = block_of_things((*mo).x, (*mo).y) {
                (*mo).bnext = *block;

                if !(*block).is_null() {
                    (**block).bprev = mo;
                }

                *block = mo;
            }
        }

        let (is_dynamic, is_glow) = light_kind(mo);

        // link into dynamic light blockmap
        if is_dynamic {
            (*mo).dlprev = ptr::null_mut();
            (*mo).dlnext = ptr::null_mut();

            // otherwise the thing is off the map
            if let Some(block) = block_of_lights((*mo).x, (*mo).y) {
                (*mo).dlnext = *block;

                if !(*block).is_null() {
                    (**block).dlprev = mo;
                }

                *block = mo;
            }
        }

        // link into sector glow list
        if is_glow {
            let sec = (*(*mo).subsector).sector;

            // As in C++, the next one does not get its `dlprev`, see bug 42.
            (*mo).dlprev = ptr::null_mut();
            (*mo).dlnext = (*sec).glow_things;

            (*sec).glow_things = mo;
        }
    }
}

/// New routine to "atomicly" move a thing.  Apart from object
/// construction and destruction, this routine should always be called
/// when moving a thing, rather than fiddling with the coordinates
/// directly (or even P_UnsetThingPos/P_SetThingPos pairs).
///
/// # Safety
///
/// The object must exist, and the level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ChangeThingPosition(mo: *mut mobj_t, x: f32, y: f32, z: f32) {
    // SAFETY: see above
    unsafe {
        P_UnsetThingPosition(mo);
        {
            (*mo).x = x;
            (*mo).y = y;
            (*mo).z = z;
        }
        P_SetThingPosition(mo);
    }
}

/// # Safety
///
/// The sector must exist, and must not be used any more.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_FreeSectorTouchNodes(sec: *mut sector_t) {
    // SAFETY: see above
    unsafe {
        let mut tn = (*sec).touch_things;
        while !tn.is_null() {
            TouchNodeFree(tn);
            tn = (*tn).sec_next;
        }
    }
}

//--------------------------------------------------------------------------
//
// BLOCK MAP ITERATORS
//
// For each line/thing in the given mapblock,
// call the passed PIT_* function.
// If the function returns false,
// exit with false without checking anything else.
//

/// The blocks from (lx, ly) to (hx, hy) which are on a map of this size, row by
/// row.
fn blocks(
    [lx, ly, hx, hy]: [c_int; 4],
    width: c_int,
    height: c_int,
) -> impl Iterator<Item = usize> {
    let (lx, hx) = (lx.max(0), hx.min(width - 1));
    let (ly, hy) = (ly.max(0), hy.min(height - 1));
    (ly..=hy).flat_map(move |by| (lx..=hx).map(move |bx| (by * width + bx) as usize))
}

/// The validcount flags are used to avoid checking lines
/// that are marked in multiple mapblocks,
/// so increment validcount before the first call
/// to P_BlockLinesIterator, then make one or more calls
/// to it.
///
/// # Safety
///
/// The level must be loaded, and `func` must accept its lines and `data`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_BlockLinesIterator(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    func: unsafe extern "C" fn(*mut line_t, *mut c_void) -> bool,
    data: *mut c_void,
) -> bool {
    // SAFETY: see above
    unsafe {
        validcount += 1;

        let corners = [
            BLOCKMAP_GET_X(x1),
            BLOCKMAP_GET_Y(y1),
            BLOCKMAP_GET_X(x2),
            BLOCKMAP_GET_Y(y2),
        ];

        for block in blocks(corners, bmap_width, bmap_height) {
            // The lists do not change while the level exists.
            for &ld in &*bmap_lines.add(block) {
                // has line already been checked ?
                if (*ld).validcount == validcount {
                    continue;
                }

                (*ld).validcount = validcount;

                // check whether line touches the given bbox
                if (*ld).bbox[BOXRIGHT] <= x1
                    || (*ld).bbox[BOXLEFT] >= x2
                    || (*ld).bbox[BOXTOP] <= y1
                    || (*ld).bbox[BOXBOTTOM] >= y2
                {
                    continue;
                }

                if !func(ld, data) {
                    return false;
                }
            }
        }
    }

    // everything was checked
    true
}

/// # Safety
///
/// The level must be loaded, and `func` must accept its objects and `data`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_BlockThingsIterator(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    func: unsafe extern "C" fn(*mut mobj_t, *mut c_void) -> bool,
    data: *mut c_void,
) -> bool {
    // SAFETY: see above
    unsafe {
        // need to expand the source by one block because large
        // things (radius limited to BLOCKMAP_UNIT) can overlap
        // into adjacent blocks.
        let corners = [
            BLOCKMAP_GET_X(x1) - 1,
            BLOCKMAP_GET_Y(y1) - 1,
            BLOCKMAP_GET_X(x2) + 1,
            BLOCKMAP_GET_Y(y2) + 1,
        ];

        for block in blocks(corners, bmap_width, bmap_height) {
            let mut mo = *bmap_things.add(block);
            while !mo.is_null() {
                // check whether thing touches the given bbox
                let r = (*mo).radius;

                let is_outside = (*mo).x + r <= x1
                    || (*mo).x - r >= x2
                    || (*mo).y + r <= y1
                    || (*mo).y - r >= y2;

                if !is_outside && !func(mo, data) {
                    return false;
                }
                mo = (*mo).bnext;
            }
        }
    }

    true
}

/// # Safety
///
/// The level must be loaded, and `func` must accept its objects and `data`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_DynamicLightIterator(
    x1: f32,
    y1: f32,
    z1: f32,
    x2: f32,
    y2: f32,
    z2: f32,
    func: unsafe extern "C" fn(*mut mobj_t, *mut c_void),
    data: *mut c_void,
) {
    // SAFETY: see above
    unsafe {
        let corners = [
            LIGHTMAP_GET_X(x1) - 1,
            LIGHTMAP_GET_Y(y1) - 1,
            LIGHTMAP_GET_X(x2) + 1,
            LIGHTMAP_GET_Y(y2) + 1,
        ];

        for block in blocks(corners, dlmap_width, dlmap_height) {
            let mut next = *dlmap_things.add(block);
            while !next.is_null() {
                let mo = next;
                next = (*mo).dlnext;

                SYS_ASSERT!(!(*mo).state.is_null());

                // skip "off" lights
                if (*(*mo).state).bright <= 0 || (*mo).dlight.r <= 0.0 {
                    continue;
                }

                // check whether radius touches the given bbox
                let r = (*mo).dlight.r;

                if (*mo).x + r <= x1
                    || (*mo).x - r >= x2
                    || (*mo).y + r <= y1
                    || (*mo).y - r >= y2
                    || (*mo).z + r <= z1
                    || (*mo).z - r >= z2
                {
                    continue;
                }

                // create shader if necessary
                if (*mo).dlight.shader.is_null() {
                    (*mo).dlight.shader = MakeDLightShader(mo);
                }

                // mo->dlight.shader->CheckReset();

                func(mo, data);
            }
        }
    }
}

/// # Safety
///
/// The sector must be part of the loaded level, and `func` must accept its
/// objects and `data`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_SectorGlowIterator(
    sec: *mut sector_t,
    _x1: f32,
    _y1: f32,
    z1: f32,
    _x2: f32,
    _y2: f32,
    _z2: f32,
    func: unsafe extern "C" fn(*mut mobj_t, *mut c_void),
    data: *mut c_void,
) {
    // SAFETY: see above
    unsafe {
        let mut next = (*sec).glow_things;
        while !next.is_null() {
            let mo = next;
            next = (*mo).dlnext;

            SYS_ASSERT!(!(*mo).state.is_null());

            // skip "off" lights
            if (*(*mo).state).bright <= 0 || (*mo).dlight.r <= 0.0 {
                continue;
            }

            // check whether radius touches the given bbox
            let r = (*mo).dlight.r;

            if (*(*mo).info).glow_type == GLOW_Floor && (*sec).f_h + r <= z1 {
                continue;
            }

            if (*(*mo).info).glow_type == GLOW_Ceiling && (*sec).c_h - r >= z1 {
                continue;
            }

            // create shader if necessary
            if (*mo).dlight.shader.is_null() {
                (*mo).dlight.shader = MakePlaneGlow(mo);
            }

            // mo->dlight.shader->CheckReset();

            func(mo, data);
        }
    }
}

//--------------------------------------------------------------------------
//
// INTERCEPT ROUTINES
//

#[unsafe(no_mangle)]
pub static mut trace: divline_t = divline_t {
    x: 0.0,
    y: 0.0,
    dx: 0.0,
    dy: 0.0,
};

/// Returns the fractional intercept point along the first divline.
/// This is only called by the addthings and addlines traversers.
pub fn P_InterceptVector(v2: &divline_t, v1: &divline_t) -> f32 {
    let den = (v1.dy * v2.dx) - (v1.dx * v2.dy);

    if den == 0.0 {
        return 0.0; // parallel
    }

    let num = (v1.x - v2.x) * v1.dy + (v2.y - v1.y) * v1.dx;

    num / den
}

/// Looks for lines in the given block
/// that intercept the given trace
/// to add to the intercepts list.
///
/// A line is crossed if its endpoints
/// are on opposite sides of the trace.
///
/// # Safety
///
/// The line must exist.
unsafe fn PIT_AddLineIntercept(
    ld: *mut line_t,
    line_trace: &divline_t,
    intercepts: &mut Vec<intercept_t>,
) {
    // SAFETY: see above
    unsafe {
        // has line already been checked ?
        if (*ld).validcount == validcount {
            return;
        }

        (*ld).validcount = validcount;

        let (v1, v2) = (*(*ld).v1, *(*ld).v2);
        let div = divline_t {
            x: v1.x,
            y: v1.y,
            dx: (*ld).dx,
            dy: (*ld).dy,
        };

        // avoid precision problems with two routines
        let (s1, s2) = if line_trace.dx > 16.0
            || line_trace.dy > 16.0
            || line_trace.dx < -16.0
            || line_trace.dy < -16.0
        {
            (
                P_PointOnDivlineSide(v1.x, v1.y, line_trace),
                P_PointOnDivlineSide(v2.x, v2.y, line_trace),
            )
        } else {
            (
                P_PointOnDivlineSide(line_trace.x, line_trace.y, &div),
                P_PointOnDivlineSide(
                    line_trace.x + line_trace.dx,
                    line_trace.y + line_trace.dy,
                    &div,
                ),
            )
        };

        // line isn't crossed ?
        if s1 == s2 {
            return;
        }

        // hit the line

        let frac = P_InterceptVector(line_trace, &div);

        // out of range?
        if !(0.0..=1.0).contains(&frac) {
            return;
        }

        intercepts.push(intercept_t {
            frac,
            thing: ptr::null_mut(),
            line: ld,
        });
    }
}

/// # Safety
///
/// The object must exist.
unsafe fn PIT_AddThingIntercept(
    thing: *mut mobj_t,
    line_trace: &divline_t,
    intercepts: &mut Vec<intercept_t>,
) {
    // SAFETY: see above
    unsafe {
        let tracepositive = (line_trace.dx >= 0.0) == (line_trace.dy >= 0.0);

        // check a corner to corner crossection for hit
        let x1 = (*thing).x - (*thing).radius;
        let x2 = (*thing).x + (*thing).radius;
        let (y1, y2) = if tracepositive {
            ((*thing).y + (*thing).radius, (*thing).y - (*thing).radius)
        } else {
            ((*thing).y - (*thing).radius, (*thing).y + (*thing).radius)
        };

        let s1 = P_PointOnDivlineSide(x1, y1, line_trace);
        let s2 = P_PointOnDivlineSide(x2, y2, line_trace);

        // line isn't crossed ?
        if s1 == s2 {
            return;
        }

        let div = divline_t {
            x: x1,
            y: y1,
            dx: x2 - x1,
            dy: y2 - y1,
        };

        let frac = P_InterceptVector(line_trace, &div);

        // out of range?
        if !(0.0..=1.0).contains(&frac) {
            return;
        }

        intercepts.push(intercept_t {
            frac,
            thing,
            line: ptr::null_mut(),
        });
    }
}

/// How a trace goes through the blocks in one direction: the step from one block
/// to the next, and the part of the first block which is left.
fn first_step(from: f32, to: f32, block_from: c_int, block_to: c_int) -> Option<(c_int, f32)> {
    let part = f64::from(from / BLOCKMAP_UNIT as f32).fract();
    if block_to > block_from && f64::from(to - from) > 0.001 {
        Some((1, (1.0 - part) as f32))
    } else if block_to < block_from && f64::from(to - from) < -0.001 {
        Some((-1, part as f32))
    } else {
        None
    }
}

/// Traces a line from x1,y1 to x2,y2,
/// calling the traverser function for each.
/// Returns true if the traverser function returns true
/// for all lines.
///
/// # Safety
///
/// The level must be loaded, and `func` must accept its lines and objects and
/// `data`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_PathTraverse(
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    flags: c_int,
    func: unsafe extern "C" fn(*mut intercept_t, *mut c_void) -> bool,
    data: *mut c_void,
) -> bool {
    let (mut x1, mut y1, mut x2, mut y2) = (x1, y1, x2, y2);
    const UNIT: f32 = BLOCKMAP_UNIT as f32;

    // a global variable in C++
    let mut intercepts = Vec::new();

    // SAFETY: see above
    unsafe {
        validcount += 1;

        // don't side exactly on a line
        if (x1 - bmap_orgx) % UNIT == 0.0 {
            x1 += 0.1;
        }

        if (y1 - bmap_orgy) % UNIT == 0.0 {
            y1 += 0.1;
        }

        let line_trace = divline_t {
            x: x1,
            y: y1,
            dx: x2 - x1,
            dy: y2 - y1,
        };
        trace = line_trace;

        x1 -= bmap_orgx;
        y1 -= bmap_orgy;
        x2 -= bmap_orgx;
        y2 -= bmap_orgy;

        let bx1 = (x1 / UNIT) as c_int;
        let by1 = (y1 / UNIT) as c_int;
        let bx2 = (x2 / UNIT) as c_int;
        let by2 = (y2 / UNIT) as c_int;

        let (bx_step, partial, ystep) = match first_step(x1, x2, bx1, bx2) {
            Some((step, partial)) => (step, partial, (y2 - y1) / (x2 - x1).abs()),
            None => (0, 1.0, 256.0),
        };

        let mut yintercept = y1 / UNIT + partial * ystep;

        let (by_step, partial, xstep) = match first_step(y1, y2, by1, by2) {
            Some((step, partial)) => (step, partial, (x2 - x1) / (y2 - y1).abs()),
            None => (0, 1.0, 256.0),
        };

        let mut xintercept = x1 / UNIT + partial * xstep;

        // Step through map blocks.
        // Count is present to prevent a round off error
        // from skipping the break.
        let mut bx = bx1;
        let mut by = by1;

        for _count in 0..64 {
            if (0..bmap_width).contains(&bx) && (0..bmap_height).contains(&by) {
                let block = (by * bmap_width + bx) as usize;

                if flags & PT_ADDLINES != 0 {
                    for &ld in &*bmap_lines.add(block) {
                        PIT_AddLineIntercept(ld, &line_trace, &mut intercepts);
                    }
                }

                if flags & PT_ADDTHINGS != 0 {
                    let mut mo = *bmap_things.add(block);
                    while !mo.is_null() {
                        PIT_AddThingIntercept(mo, &line_trace, &mut intercepts);
                        mo = (*mo).bnext;
                    }
                }
            }

            if bx == bx2 && by == by2 {
                break;
            }

            if by == yintercept as c_int {
                yintercept += ystep;
                bx += bx_step;
            } else if bx == xintercept as c_int {
                xintercept += xstep;
                by += by_step;
            }
        }

        // go through the sorted list

        std_sort(&mut intercepts, |a, b| a.frac < b.frac);

        for mut intercept in intercepts {
            if !func(&mut intercept, data) {
                // don't bother going further
                return false;
            }
        }
    }

    // everything was traversed
    true
}

//--------------------------------------------------------------------------
//
//  BLOCKMAP GENERATION
//

/// # Safety
///
/// The block must be on the map.
unsafe fn BlockAdd(bnum: c_int, ld: *mut line_t) {
    // SAFETY: see above
    unsafe {
        SYS_ASSERT!((bnum as usize) < array_sizes[0]);
        (*bmap_lines.add(bnum as usize)).push(ld);
    }
}

/// # Safety
///
/// The line must be part of the level, and inside the area of the blockmap.
unsafe fn BlockAddLine(ld: *mut line_t) {
    // SAFETY: see above
    unsafe {
        let mut x0 = ((*(*ld).v1).x - bmap_orgx) as c_int;
        let mut y0 = ((*(*ld).v1).y - bmap_orgy) as c_int;
        let mut x1 = ((*(*ld).v2).x - bmap_orgx) as c_int;
        let mut y1 = ((*(*ld).v2).y - bmap_orgy) as c_int;

        // swap endpoints if horizontally backward
        if x1 < x0 {
            (x0, x1) = (x1, x0);
            (y0, y1) = (y1, y0);
        }

        SYS_ASSERT!(0 <= x0 && (x0 / BLOCKMAP_UNIT) < bmap_width);
        SYS_ASSERT!(0 <= y0 && (y0 / BLOCKMAP_UNIT) < bmap_height);
        SYS_ASSERT!(0 <= x1 && (x1 / BLOCKMAP_UNIT) < bmap_width);
        SYS_ASSERT!(0 <= y1 && (y1 / BLOCKMAP_UNIT) < bmap_height);

        // check if this line spans multiple blocks.

        let x_dist = ((x1 / BLOCKMAP_UNIT) - (x0 / BLOCKMAP_UNIT)).abs();
        let y_dist = ((y1 / BLOCKMAP_UNIT) - (y0 / BLOCKMAP_UNIT)).abs();

        let y_sign = if y1 >= y0 { 1 } else { -1 };

        // handle the simple cases: same column or same row

        let blocknum = (y0 / BLOCKMAP_UNIT) * bmap_width + (x0 / BLOCKMAP_UNIT);

        if y_dist == 0 {
            for i in 0..=x_dist {
                BlockAdd(blocknum + i, ld);
            }

            return;
        }

        if x_dist == 0 {
            for i in 0..=y_dist {
                BlockAdd(blocknum + i * y_sign * bmap_width, ld);
            }

            return;
        }

        // -AJA- 2000/12/09: rewrote the general case

        SYS_ASSERT!(x1 > x0);

        let slope = (y1 - y0) as f32 / (x1 - x0) as f32;

        // handle each column of blocks in turn
        for i in 0..=x_dist {
            // compute intersection of column with line
            let sx = if i == 0 { x0 } else { 128 * (x0 / 128 + i) };
            let ex = if i == x_dist {
                x1
            } else {
                128 * (x0 / 128 + i) + 127
            };

            let sy = y0 + (slope * (sx - x0) as f32) as c_int;
            let ey = y0 + (slope * (ex - x0) as f32) as c_int;

            SYS_ASSERT!(sx <= ex);

            let y_dist = ((ey / 128) - (sy / 128)).abs();

            for j in 0..=y_dist {
                let blocknum = (sy / 128 + j * y_sign) * bmap_width + (sx / 128);

                BlockAdd(blocknum, ld);
            }
        }
    }
}

/// # Safety
///
/// The lines of the level must be loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_GenerateBlockMap(
    min_x: c_int,
    min_y: c_int,
    max_x: c_int,
    max_y: c_int,
) {
    // SAFETY: see above
    unsafe {
        bmap_orgx = (min_x - 8) as f32;
        bmap_orgy = (min_y - 8) as f32;
        bmap_width = BLOCKMAP_GET_X(max_x as f32) + 1;
        bmap_height = BLOCKMAP_GET_Y(max_y as f32) + 1;

        let (width, height) = (bmap_width, bmap_height);
        let btotal = width * height;

        debug!("GenerateBlockmap: MAP ({min_x},{min_y}) -> ({max_x},{max_y})");
        debug!("GenerateBlockmap: BLOCKS {width} x {height}  TOTAL {btotal}");

        // setup blk_cur_lines array.  Initially all lists are empty.

        bmap_lines = new_array(btotal as usize, Vec::new());
        array_sizes[0] = btotal as usize;

        // process each linedef of the map
        for i in 0..numlines as usize {
            BlockAddLine(lines.add(i));
        }
    }
}
