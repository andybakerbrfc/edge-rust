//! Movement/collision utility functions, as used by functions in `p_map`.
//! Gap/extrafloor utility functions.
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_maputl.cc`.  `P_PointOnDivlineThick`,
//! `P_ThingOnLineSide`, `P_ThingsInArea` and `P_DumpExtraFloors` were not called,
//! so they are left out.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::{c_int, c_uint};
use std::ptr;

use crate::bridge::I_Error;
use crate::m_bbox::{BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP};
use crate::play::constants::{
    NF_V5_SUBSECTOR, ST_HORIZONTAL, ST_NEGATIVE, ST_POSITIVE, ST_VERTICAL,
};
use crate::play::ddf::line::{
    EXFL_BoomTex, EXFL_Flooder, EXFL_Liquid, EXFL_NoShade, EXFL_Present, EXFL_SeeThrough,
    EXFL_Thick, EXFL_Water, sliding_door_c,
};
use crate::play::ddf::thing::{EF_WATERWALKER, MF_CORPSE, MF_SOLID, MF_SPECIAL};
use crate::play::p_mobj::mobj_t;
use crate::play::p_setup::{nodes, sectors, subsectors};
use crate::play::r_defs::{divline_t, extrafloor_t, line_t, sector_t, vgap_t};
use crate::play::r_misc::root_node;
use crate::play::{SYS_ASSERT, layout};

/// From cpp/src/p_local.h: put the thing on the floor.
pub const ONFLOORZ: f32 = i32::MIN as f32;
/// From cpp/src/p_local.h: hang the thing from the ceiling.
pub const ONCEILINGZ: f32 = i32::MAX as f32;

// `slopetype_t` in cpp/src/r_defs.h

// `extrafloor_type_e` in cpp/ddf/line.h

/// A horizontal sliding door which moves, from `cpp/src/p_spec.h`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct slider_move_t {
    pub info: *const sliding_door_c,
    pub line: *mut line_t,
    /// current distance it has opened
    pub opening: f32,
    /// target distance
    pub target: f32,
    /// length of line
    pub line_len: f32,
    /// 1 = opening, 0 = waiting, -1 = closing
    pub direction: c_int,
    /// tics to wait at the top
    pub waited: c_int,
    pub sfxstarted: bool,
    pub final_open: bool,
}

// The C++ side checks the same numbers, in cpp/src/rust_layout.cc.
layout!(slider_move_t: 40 {
    info: 0,
    line: 8,
    opening: 16,
    target: 20,
    line_len: 24,
    direction: 28,
    waited: 32,
    sfxstarted: 36,
    final_open: 37,
});

/// Gives an estimation of distance (not exact)
///
/// `P_ApproxDistance` with two arguments.
#[unsafe(no_mangle)]
pub extern "C" fn P_ApproxDistance_2D(dx: f32, dy: f32) -> f32 {
    let dx = dx.abs();
    let dy = dy.abs();

    if dy > dx {
        dy + dx / 2.0
    } else {
        dx + dy / 2.0
    }
}

/// `P_ApproxDistance` with three arguments.
#[unsafe(no_mangle)]
pub extern "C" fn P_ApproxDistance_3D(dx: f32, dy: f32, dz: f32) -> f32 {
    let dz = dz.abs();

    let dxy = P_ApproxDistance_2D(dx, dy);

    if dz > dxy {
        dz + dxy / 2.0
    } else {
        dxy + dz / 2.0
    }
}

/// Gives an estimation of slope (not exact)
///
/// -AJA- 1999/09/11: written.
#[unsafe(no_mangle)]
pub extern "C" fn P_ApproxSlope(dx: f32, dy: f32, dz: f32) -> f32 {
    let mut dist = P_ApproxDistance_2D(dx, dy);

    // kludge to prevent overflow or division by zero.
    if dist < 1.0 / 32.0 {
        dist = 1.0 / 32.0;
    }

    dz / dist
}

/// Where the line from (x1, y1) to (x2, y2) crosses `div`.
#[unsafe(no_mangle)]
pub extern "C" fn P_ComputeIntersection(
    div: &divline_t,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    ix: &mut f32,
    iy: &mut f32,
) {
    if div.dx == 0.0 {
        *ix = div.x;
        *iy = y1 + (y2 - y1) * (div.x - x1) / (x2 - x1);
    } else if div.dy == 0.0 {
        *iy = div.y;
        *ix = x1 + (x2 - x1) * (div.y - y1) / (y2 - y1);
    } else {
        // perpendicular distances (unnormalised)
        let p1 = (x1 - div.x) * div.dy - (y1 - div.y) * div.dx;
        let p2 = (x2 - div.x) * div.dy - (y2 - div.y) * div.dx;

        *ix = x1 + (x2 - x1) * p1 / (p1 - p2);
        *iy = y1 + (y2 - y1) * p1 / (p1 - p2);
    }
}

/// Tests which side of the line the given point lies on.
/// Returns 0 (front/right) or 1 (back/left).  If the point lies
/// directly on the line, result is undefined (either 0 or 1).
#[unsafe(no_mangle)]
pub extern "C" fn P_PointOnDivlineSide(x: f32, y: f32, div: &divline_t) -> c_int {
    if div.dx == 0.0 {
        return if (x <= div.x) ^ (div.dy > 0.0) { 0 } else { 1 };
    }

    if div.dy == 0.0 {
        return if (y <= div.y) ^ (div.dx < 0.0) { 0 } else { 1 };
    }

    let dx = x - div.x;
    let dy = y - div.y;

    // try to quickly decide by looking at sign bits
    if (div.dy < 0.0) ^ (div.dx < 0.0) ^ (dx < 0.0) ^ (dy < 0.0) {
        // left is negative
        return if (div.dy < 0.0) ^ (dx < 0.0) { 1 } else { 0 };
    }

    let left = dx * div.dy;
    let right = dy * div.dx;

    if right < left { 0 } else { 1 }
}

/// Considers the line to be infinite
/// Returns side 0 or 1, -1 if box crosses the line.
///
/// # Safety
///
/// The line must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_BoxOnLineSide(tmbox: &[f32; 4], ld: *const line_t) -> c_int {
    // SAFETY: the line exists, and so do its vertices
    let (div, slopetype) = unsafe {
        let v1 = *(*ld).v1;
        (
            divline_t {
                x: v1.x,
                y: v1.y,
                dx: (*ld).dx,
                dy: (*ld).dy,
            },
            (*ld).slopetype,
        )
    };

    let (p1, p2) = match slopetype {
        ST_HORIZONTAL => horizontal_sides(tmbox, &div),
        ST_VERTICAL => vertical_sides(tmbox, &div),
        ST_POSITIVE => positive_sides(tmbox, &div),
        ST_NEGATIVE => negative_sides(tmbox, &div),
        _ => (0, 0),
    };

    if p1 == p2 { p1 } else { -1 }
}

/// Considers the line to be infinite
/// Returns side 0 or 1, -1 if box crosses the line.
#[unsafe(no_mangle)]
pub extern "C" fn P_BoxOnDivLineSide(tmbox: &[f32; 4], div: &divline_t) -> c_int {
    let (p1, p2) = if div.dy == 0.0 {
        horizontal_sides(tmbox, div)
    } else if div.dx == 0.0 {
        vertical_sides(tmbox, div)
    } else if div.dy / div.dx > 0.0 {
        // optimise ?
        positive_sides(tmbox, div)
    } else {
        negative_sides(tmbox, div)
    };

    if p1 == p2 { p1 } else { -1 }
}

// The sides of two corners of the box, for each direction of the line.  Shared
// by `P_BoxOnLineSide` and `P_BoxOnDivLineSide`.

fn horizontal_sides(tmbox: &[f32; 4], div: &divline_t) -> (c_int, c_int) {
    let flip = div.dx < 0.0;
    (
        c_int::from((tmbox[BOXTOP] > div.y) ^ flip),
        c_int::from((tmbox[BOXBOTTOM] > div.y) ^ flip),
    )
}

fn vertical_sides(tmbox: &[f32; 4], div: &divline_t) -> (c_int, c_int) {
    let flip = div.dy < 0.0;
    (
        c_int::from((tmbox[BOXRIGHT] < div.x) ^ flip),
        c_int::from((tmbox[BOXLEFT] < div.x) ^ flip),
    )
}

fn positive_sides(tmbox: &[f32; 4], div: &divline_t) -> (c_int, c_int) {
    (
        P_PointOnDivlineSide(tmbox[BOXLEFT], tmbox[BOXTOP], div),
        P_PointOnDivlineSide(tmbox[BOXRIGHT], tmbox[BOXBOTTOM], div),
    )
}

fn negative_sides(tmbox: &[f32; 4], div: &divline_t) -> (c_int, c_int) {
    (
        P_PointOnDivlineSide(tmbox[BOXRIGHT], tmbox[BOXTOP], div),
        P_PointOnDivlineSide(tmbox[BOXLEFT], tmbox[BOXBOTTOM], div),
    )
}

//------------------------------------------------------------------------
//
//  GAP UTILITY FUNCTIONS
//

/// Gaps which are being computed.
///
/// In C++ these were arrays of 32 or 100 gaps, which were not checked.  Here
/// there is always room for 100, and one more ends the program.
struct Gaps {
    list: [vgap_t; 100],
    num: usize,
}

impl Gaps {
    fn new() -> Self {
        Self {
            list: [vgap_t { f: 0.0, c: 0.0 }; 100],
            num: 0,
        }
    }

    fn push(&mut self, f: f32, c: f32) {
        if self.num == self.list.len() {
            I_Error("INTERNAL ERROR: too many gaps between extrafloors\n");
        }
        self.list[self.num] = vgap_t { f, c };
        self.num += 1;
    }

    fn as_slice(&self) -> &[vgap_t] {
        &self.list[..self.num]
    }

    /// Writes the gaps to the memory of a line or sector.
    ///
    /// # Safety
    ///
    /// `dest` must have room for them.
    unsafe fn write(&self, dest: *mut vgap_t) -> i16 {
        // SAFETY: see above
        unsafe { ptr::copy_nonoverlapping(self.list.as_ptr(), dest, self.num) };
        self.num as i16
    }
}

fn GAP_RemoveSolid(dest: &Gaps, z1: f32, z2: f32) -> Gaps {
    let mut new_gaps = Gaps::new();

    for gap in dest.as_slice() {
        if gap.c <= gap.f {
            continue; // ignore empty gaps.
        }

        if z1 <= gap.f && z2 >= gap.c {
            continue; // completely blocks it.
        }

        if z1 >= gap.c || z2 <= gap.f {
            // no intersection.

            new_gaps.push(gap.f, gap.c);
            continue;
        }

        // partial intersections.

        if z1 > gap.f {
            new_gaps.push(gap.f, z1);
        }

        if z2 < gap.c {
            new_gaps.push(z2, gap.c);
        }
    }

    new_gaps
}

/// # Safety
///
/// The sector must exist.  The thing can be null.
unsafe fn GAP_Construct(sec: *const sector_t, thing: *const mobj_t) -> Gaps {
    let mut gaps = Gaps::new();

    // SAFETY: see above, and the extrafloors of the sector exist
    unsafe {
        // early out for FUBAR sectors
        if (*sec).f_h >= (*sec).c_h {
            return gaps;
        }

        gaps.push((*sec).f_h, (*sec).c_h);

        let mut ef = (*sec).bottom_ef;
        while !ef.is_null() {
            gaps = GAP_RemoveSolid(&gaps, (*ef).bottom_h, (*ef).top_h);
            ef = (*ef).higher;
        }

        // -- handle WATER WALKERS --

        if thing.is_null() || (*thing).extendedflags & EF_WATERWALKER == 0 {
            return gaps;
        }

        let mut ef = (*sec).bottom_liq;
        while !ef.is_null() {
            if !(*ef).ef_info.is_null() && (*(*ef).ef_info).r#type & EXFL_Water != 0 {
                gaps = GAP_RemoveSolid(&gaps, (*ef).bottom_h, (*ef).top_h);
            }
            ef = (*ef).higher;
        }
    }

    gaps
}

/// # Safety
///
/// The sector must exist.
unsafe fn GAP_SightConstruct(sec: *const sector_t) -> Gaps {
    let mut gaps = Gaps::new();

    // SAFETY: see above, and the extrafloors of the sector exist
    unsafe {
        // early out for closed or FUBAR sectors
        if (*sec).c_h <= (*sec).f_h {
            return gaps;
        }

        gaps.push((*sec).f_h, (*sec).c_h);

        for first in [(*sec).bottom_ef, (*sec).bottom_liq] {
            let mut ef = first;
            while !ef.is_null() {
                if (*ef).ef_info.is_null() || (*(*ef).ef_info).r#type & EXFL_SeeThrough == 0 {
                    gaps = GAP_RemoveSolid(&gaps, (*ef).bottom_h, (*ef).top_h);
                }
                ef = (*ef).higher;
            }
        }
    }

    gaps
}

fn GAP_Restrict(dest: &Gaps, src: &Gaps) -> Gaps {
    let mut new_gaps = Gaps::new();

    for s in src.as_slice() {
        // ignore empty gaps.
        if s.c <= s.f {
            continue;
        }

        for d in dest.as_slice() {
            // ignore empty gaps.
            if d.c <= d.f {
                continue;
            }

            let f = if s.f > d.f { s.f } else { d.f };
            let c = if s.c < d.c { s.c } else { d.c };

            if f < c {
                new_gaps.push(f, c);
            }
        }
    }

    new_gaps
}

/// Find the best gap that the thing could fit in, given a certain Z
/// position (z1 is foot, z2 is head).  Assuming at least two gaps exist,
/// the best gap is chosen as follows:
///
/// 1. if the thing fits in one of the gaps without moving vertically,
///    then choose that gap.
///
/// 2. if there is only *one* gap which the thing could fit in, then
///    choose that gap.
///
/// 3. if there is multiple gaps which the thing could fit in, choose
///    the gap whose floor is closest to the thing's current Z.
///
/// 4. if there is no gaps which the thing could fit in, do the same.
///
/// Returns the gap number, or -1 if there are no gaps at all.
///
/// # Safety
///
/// `gaps` must have `gap_num` gaps.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_FindThingGap(
    gaps: *const vgap_t,
    gap_num: c_int,
    z1: f32,
    z2: f32,
) -> c_int {
    let mut fit_num = 0;
    let mut fit_last = -1;

    let mut fit_closest = -1;
    let mut fit_mindist = f32::MAX;

    let mut nofit_closest = -1;
    let mut nofit_mindist = f32::MAX;

    // check for trivial gaps...

    if gap_num == 0 {
        return -1;
    } else if gap_num == 1 {
        return 0;
    }

    // There are 2 or more gaps.  Now it gets interesting :-)

    for i in 0..gap_num {
        // SAFETY: see above
        let gap = unsafe { *gaps.add(i as usize) };

        if z1 >= gap.f && z2 <= gap.c {
            // [1]
            return i;
        }

        let dist = (z1 - gap.f).abs();

        if z2 - z1 <= gap.c - gap.f {
            // [2]
            fit_num += 1;

            fit_last = i;
            if dist < fit_mindist {
                // [3]
                fit_mindist = dist;
                fit_closest = i;
            }
        } else if dist < nofit_mindist {
            // [4]
            nofit_mindist = dist;
            nofit_closest = i;
        }
    }

    match fit_num {
        1 => fit_last,
        0 => nofit_closest,
        _ => fit_closest,
    }
}

/// Determine the initial floorz and ceilingz that a thing placed at a
/// particular Z would have.  Returns the nominal Z height.  Some special
/// values of Z are recognised: ONFLOORZ & ONCEILINGZ.
///
/// # Safety
///
/// The thing and the sector must exist.  `f` and `c` can be fields of the thing.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ComputeThingGap(
    thing: *const mobj_t,
    sec: *const sector_t,
    z: f32,
    f: *mut f32,
    c: *mut f32,
) -> f32 {
    let mut z = z;

    // SAFETY: see above
    unsafe {
        let temp_gaps = GAP_Construct(sec, thing);

        if z == ONFLOORZ {
            z = (*sec).f_h;
        }

        if z == ONCEILINGZ {
            z = (*sec).c_h - (*thing).height;
        }

        let list = temp_gaps.as_slice();
        let found = P_FindThingGap(list.as_ptr(), list.len() as c_int, z, z + (*thing).height);

        if found < 0 {
            // thing is stuck in a closed door.
            *c = (*sec).f_h;
            *f = *c;
            return *f;
        }

        *f = list[found as usize].f;
        *c = list[found as usize].c;
    }

    z
}

/// Determine the gaps between the front & back sectors of the line,
/// taking into account any extra floors.
///
/// -AJA- 1999/07/19: This replaces P_LineOpening.
///
/// # Safety
///
/// The line must be part of the loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ComputeGaps(ld: *mut line_t) {
    // SAFETY: see above
    unsafe {
        let front = (*ld).frontsector;
        let back = (*ld).backsector;

        (*ld).blocked = true;
        (*ld).gap_num = 0;

        if front.is_null() || back.is_null() {
            // single sided line
            return;
        }

        // NOTE: this check is rather lax.  It mirrors the check in original
        // Doom r_bsp.c, in order for transparent doors to work properly.
        // In particular, the blocked flag can be clear even when one of the
        // sectors is closed (has ceiling <= floor).

        if (*back).c_h <= (*front).f_h || (*front).c_h <= (*back).f_h {
            // closed door.

            // -AJA- MUNDO HACK for slopes!!!!
            if !(*front).f_slope.is_null()
                || !(*back).f_slope.is_null()
                || !(*front).c_slope.is_null()
                || !(*back).c_slope.is_null()
            {
                (*ld).blocked = false;
            }

            return;
        }

        // FIXME: strictly speaking this is not correct, as the front or
        // back sector may be filled up with thick opaque extrafloors.
        (*ld).blocked = false;

        // handle horizontal sliders
        if !(*ld).slide_door.is_null() {
            let smov = (*ld).slider_move;

            if smov.is_null() {
                return;
            }

            // these semantics copied from XDoom
            if (*smov).direction > 0 && (*smov).opening < (*smov).target * 0.5 {
                return;
            }

            if (*smov).direction < 0 && (*smov).opening < (*smov).target * 0.75 {
                return;
            }
        }

        // handle normal gaps ("movement" gaps)

        let front_gaps = GAP_Construct(front, ptr::null());
        let back_gaps = GAP_Construct(back, ptr::null());

        (*ld).gap_num = GAP_Restrict(&front_gaps, &back_gaps).write((*ld).gaps);
    }
}

/// `exfloor_fit_e` in C++.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum exfloor_fit_e {
    EXFIT_Ok,
    EXFIT_StuckInCeiling,
    EXFIT_StuckInFloor,
    EXFIT_StuckInExtraFloor,
}

/// Check if a solid extrafloor fits.
///
/// # Safety
///
/// The sector must exist.
pub unsafe fn P_ExtraFloorFits(sec: *const sector_t, z1: f32, z2: f32) -> exfloor_fit_e {
    // SAFETY: see above, and the extrafloors of the sector exist
    unsafe {
        if z2 > (*sec).c_h {
            return exfloor_fit_e::EXFIT_StuckInCeiling;
        }

        if z1 < (*sec).f_h {
            return exfloor_fit_e::EXFIT_StuckInFloor;
        }

        let mut ef = (*sec).bottom_ef;
        while !ef.is_null() && !(*ef).higher.is_null() {
            let bottom = (*ef).bottom_h;
            let top = (*ef).top_h;

            SYS_ASSERT!(top >= bottom);

            // here is another solid extrafloor, check for overlap
            if z2 > bottom && z1 < top {
                return exfloor_fit_e::EXFIT_StuckInExtraFloor;
            }
            ef = (*ef).higher;
        }
    }

    exfloor_fit_e::EXFIT_Ok
}

/// Puts the new extrafloor into a list which is sorted by height.
///
/// Part of `P_AddExtraFloor`, which had this code for each of both lists.
///
/// # Safety
///
/// Everything in the list must exist.
unsafe fn link_extrafloor(
    newbie: *mut extrafloor_t,
    list_bottom: *mut *mut extrafloor_t,
    list_top: *mut *mut extrafloor_t,
) {
    // SAFETY: see above
    unsafe {
        // find place to link into.  cur will be the next higher extrafloor,
        // or NULL if this is the highest.

        let mut cur = *list_bottom;
        while !cur.is_null() {
            if (*cur).bottom_h > (*newbie).bottom_h {
                break;
            }
            cur = (*cur).higher;
        }

        (*newbie).higher = cur;
        (*newbie).lower = if cur.is_null() {
            *list_top
        } else {
            (*cur).lower
        };

        if (*newbie).higher.is_null() {
            *list_top = newbie;
        } else {
            (*(*newbie).higher).lower = newbie;
        }

        if (*newbie).lower.is_null() {
            *list_bottom = newbie;
        } else {
            (*(*newbie).lower).higher = newbie;
        }
    }
}

/// Adds the extrafloor which the line defines to the sector.
///
/// # Safety
///
/// The level must be loaded, and both must be part of it.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_AddExtraFloor(sec: *mut sector_t, line: *mut line_t) {
    // SAFETY: see above.  `exfloor_first` has room for `exfloor_max`.
    unsafe {
        let ctrl = (*line).frontsector;
        // `move` copies the pointer, and does not borrow the sector
        let number = move || sec.offset_from(sectors);

        SYS_ASSERT!(!(*line).special.is_null());

        let ef_info = &raw const (*(*line).special).ef;
        let r#type = (*ef_info).r#type;

        SYS_ASSERT!(r#type & EXFL_Present != 0);

        //
        // -- create new extrafloor --
        //

        SYS_ASSERT!((*sec).exfloor_used <= (*sec).exfloor_max);

        if (*sec).exfloor_used == (*sec).exfloor_max {
            I_Error(&format!(
                "INTERNAL ERROR: extrafloor overflow in sector {}\n",
                number()
            ));
        }

        let newbie = (*sec).exfloor_first.add((*sec).exfloor_used as usize);
        (*sec).exfloor_used += 1;

        let mut bottom = &raw mut (*ctrl).floor;
        let mut top = if r#type & EXFL_Thick != 0 {
            &raw mut (*ctrl).ceil
        } else {
            bottom
        };

        // Handle the BOOMTEX flag (Boom compatibility)
        if r#type & EXFL_BoomTex != 0 {
            bottom = &raw mut (*ctrl).ceil;
            top = &raw mut (*sec).floor;
        }

        let bottom_h = (*ctrl).f_h;
        let top_h = if r#type & EXFL_Thick != 0 {
            (*ctrl).c_h
        } else {
            bottom_h
        };

        if top_h < bottom_h {
            I_Error(&format!(
                "Bad Extrafloor in sector #{}: z range is {bottom_h:.0} / {top_h:.0}\n",
                number()
            ));
        }

        *newbie = extrafloor_t {
            higher: ptr::null_mut(),
            lower: ptr::null_mut(),
            sector: sec,
            top_h,
            bottom_h,
            top,
            bottom,
            p: &raw mut (*ctrl).props,
            ef_info,
            ef_line: line,
            // Insert into the dummy's linked list
            ctrl_next: (*ctrl).control_floors,
        };
        (*ctrl).control_floors = newbie;

        //
        // -- handle liquid extrafloors --
        //

        if r#type & EXFL_Liquid != 0 {
            link_extrafloor(newbie, &raw mut (*sec).bottom_liq, &raw mut (*sec).top_liq);
            return;
        }

        //
        // -- handle solid extrafloors --
        //

        // check if fits
        let place = match P_ExtraFloorFits(sec, bottom_h, top_h) {
            exfloor_fit_e::EXFIT_Ok => None,
            exfloor_fit_e::EXFIT_StuckInCeiling => Some("'s ceiling"),
            exfloor_fit_e::EXFIT_StuckInFloor => Some("'s floor"),
            exfloor_fit_e::EXFIT_StuckInExtraFloor => Some(" in another extrafloor"),
        };
        if let Some(place) = place {
            I_Error(&format!(
                "Extrafloor with z range of {bottom_h:.0} / {top_h:.0} is stuck \
                 in sector #{}{place}.\n",
                number()
            ));
        }

        link_extrafloor(newbie, &raw mut (*sec).bottom_ef, &raw mut (*sec).top_ef);
    }
}

/// Gives each region of the sector its light and other properties.
///
/// # Safety
///
/// The sector must be part of the loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_FloodExtraFloors(sector: *mut sector_t) {
    let mut flood_p = ptr::null_mut();
    let mut last_p = ptr::null_mut();

    // SAFETY: see above
    unsafe {
        (*sector).p = &raw mut (*sector).props;

        // traverse downwards, stagger both lists
        let mut S = (*sector).top_ef;
        let mut L = (*sector).top_liq;

        while !S.is_null() || !L.is_null() {
            let C;
            if L.is_null() || (!S.is_null() && (*S).bottom_h > (*L).bottom_h) {
                C = S;
                S = (*S).lower;
            } else {
                C = L;
                L = (*L).lower;
            }

            let props = &raw mut (*(*(*C).ef_line).frontsector).props;
            let r#type = (*(*C).ef_info).r#type;

            if r#type & EXFL_Flooder != 0 {
                flood_p = props;
                last_p = props;
                (*C).p = props;

                if r#type & EXFL_Liquid != 0 && (*C).bottom_h >= (*sector).c_h {
                    (*sector).p = flood_p;
                }

                continue;
            }

            if r#type & EXFL_NoShade != 0 {
                if last_p.is_null() {
                    last_p = props;
                }

                (*C).p = last_p;
                continue;
            }

            last_p = if flood_p.is_null() { props } else { flood_p };
            (*C).p = last_p;
        }
    }
}

/// # Safety
///
/// The sector must be part of the loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_RecomputeGapsAroundSector(sec: *mut sector_t) {
    // SAFETY: see above.  `sight_gaps` has room for the gaps of all extrafloors.
    unsafe {
        for i in 0..(*sec).linecount as usize {
            P_ComputeGaps(*(*sec).lines.add(i));
        }

        // now do the sight gaps...

        if (*sec).c_h <= (*sec).f_h {
            (*sec).sight_gap_num = 0;
            return;
        }

        (*sec).sight_gap_num = GAP_SightConstruct(sec).write((*sec).sight_gaps);
    }
}

fn PST_CheckBBox(bspcoord: &[f32; 4], test: &[f32; 4]) -> bool {
    !(test[BOXRIGHT] < bspcoord[BOXLEFT]
        || test[BOXLEFT] > bspcoord[BOXRIGHT]
        || test[BOXTOP] < bspcoord[BOXBOTTOM]
        || test[BOXBOTTOM] > bspcoord[BOXTOP])
}

/// # Safety
///
/// The level must be loaded.
unsafe fn TraverseSubsec(
    bspnum: c_uint,
    bbox: &[f32; 4],
    func: &dyn Fn(*const mobj_t) -> bool,
) -> bool {
    // SAFETY: the nodes, subsectors and things of the level exist
    unsafe {
        // just a normal node ?
        if bspnum & NF_V5_SUBSECTOR == 0 {
            let node = *nodes.add(bspnum as usize);

            // recursively check the children nodes
            // OPTIMISE: check against partition lines instead of bboxes.

            return (0..2).all(|i| {
                !PST_CheckBBox(&node.bbox[i], bbox) || TraverseSubsec(node.children[i], bbox, func)
            });
        }

        // the sharp end: check all things in the subsector

        let sub = subsectors.add((bspnum & !NF_V5_SUBSECTOR) as usize);

        let mut obj = (*sub).thinglist;
        while !obj.is_null() {
            if !func(obj) {
                return false;
            }
            obj = (*obj).snext;
        }
    }

    true
}

/// Iterate over all things that touch a certain rectangle on the map,
/// using the BSP tree.
///
/// If any function returns false, then this routine returns false and
/// nothing else is checked.  Otherwise true is returned.
///
/// # Safety
///
/// The level must be loaded.
unsafe fn P_SubsecThingIterator(bbox: &[f32; 4], func: &dyn Fn(*const mobj_t) -> bool) -> bool {
    // SAFETY: see above
    unsafe { TraverseSubsec(root_node, bbox, func) }
}

/// The line was the global `checkempty_line` in C++.
///
/// # Safety
///
/// The thing and the line must exist.
unsafe fn PST_CheckThingLine(mo: *const mobj_t, line: *const line_t) -> bool {
    // SAFETY: see above
    unsafe {
        let mut bbox = [0.0; 4];

        bbox[BOXLEFT] = (*mo).x - (*mo).radius;
        bbox[BOXRIGHT] = (*mo).x + (*mo).radius;
        bbox[BOXBOTTOM] = (*mo).y - (*mo).radius;
        bbox[BOXTOP] = (*mo).y + (*mo).radius;

        // found a thing on the line ?
        if P_BoxOnLineSide(&bbox, line) != -1 {
            return true;
        }

        // ignore corpses and pickup items
        if (*mo).flags & MF_SOLID == 0 && (*mo).flags & MF_CORPSE != 0 {
            return true;
        }

        (*mo).flags & MF_SPECIAL != 0
    }
}

/// Checks if there are any things touching the given line.
///
/// # Safety
///
/// The line must be part of the loaded level.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_ThingsOnLine(ld: *const line_t) -> bool {
    // SAFETY: see above
    unsafe {
        let bbox = (*ld).bbox;
        !P_SubsecThingIterator(&bbox, &|mo| PST_CheckThingLine(mo, ld))
    }
}
