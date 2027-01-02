//! EDGE Sight Code
//!
//! Based on the DOOM source code, released by Id Software under the
//! following copyright:
//!
//!   Copyright (C) 1993-1996 by id Software, Inc.
//!
//! A translation of `cpp/src/p_sight.cc`.

//  -AJA- 2001/07/24: New sight code.
//
//  Works like this: First we do what the original DOOM source did,
//  traverse the BSP to find lines that intersecting the LOS ray.  We
//  keep the top/bottom slope optimisation too.
//
//  The difference is that we remember where abouts the intercepts
//  occur, and if the basic LOS check succeeds (e.g. no one-sided
//  lines blocking view) then we use the intercept list to check for
//  extrafloors that block the view.

#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]

use std::ffi::c_uint;
use std::ptr;

use crate::m_bbox::{BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP};
use crate::m_math::{angle_t, vec2_t};
use crate::play::constants::{MLF_SightBlock, MLF_TwoSided, NF_V5_SUBSECTOR};
use crate::play::ddf::thing::EF_MONSTER;
use crate::play::p_maputl::{P_ApproxDistance_2D, P_PointOnDivlineSide};
use crate::play::p_mobj::mobj_t;
use crate::play::p_setup::{nodes, numsubsectors, subsectors};
use crate::play::r_defs::{divline_t, sector_t, subsector_t};
use crate::play::r_misc::{R_PointInSubsector, R_PointToAngle, root_node, validcount};

const ANG180: angle_t = 0x8000_0000;

/// From cpp/src/dm_defs.h.
const INVISIBLE: f32 = 0.0;

// `lineflag_e` in cpp/src/dm_data.h

/// The global `sight_I` and `wall_icpts` in C++.
struct sight_info_t {
    /// source position (dx/dy is vector to dest)
    src: divline_t,
    src_z: f32,

    /// dest position
    dest: vec2_t,
    dest_sub: *mut subsector_t,

    /// angle from src->dest, for fast seg check
    angle: angle_t,

    /// slopes from source to top/bottom of destination.  They will be
    /// updated when one or two-sided lines are encountered.  If they
    /// close up completely, then no other heights need to be checked.
    ///
    /// NOTE: the values are not real slopes, the distance from src to
    ///       dest is the implied denominator.
    top_slope: f32,
    bottom_slope: f32,

    /// bounding box on LOS line (idea pinched from PrBOOM).
    bbox: [f32; 4],

    /// true if one of the sectors contained extrafloors
    exfloors: bool,

    /// intercepts found during first pass
    wall_icpts: Vec<wall_intercept_t>,
}

struct wall_intercept_t {
    /// fractional distance, 0.0 -> 1.0
    frac: f32,

    /// sector that faces the source from this intercept point
    sector: *mut sector_t,
}

impl sight_info_t {
    /// Returns false if LOS is blocked by the given subsector, otherwise
    /// true.  Note: extrafloors are not checked here.
    ///
    /// # Safety
    ///
    /// The subsector must be part of the level.
    unsafe fn CrossSubsector(&mut self, sub: *mut subsector_t) -> bool {
        // SAFETY: everything in a level exists
        unsafe {
            // check lines
            let mut next = (*sub).segs;
            while !next.is_null() {
                let seg = next;
                next = (*seg).sub_next;

                if (*seg).miniseg {
                    continue;
                }

                // ignore segs that face away from the source.  We only want to
                // process linedefs on the _far_ side of each subsector.
                //
                if (*seg).angle.wrapping_sub(self.angle) < ANG180 {
                    continue;
                }

                let ld = (*seg).linedef;

                // line already checked ? (e.g. multiple segs on it)
                if (*ld).validcount == validcount {
                    continue;
                }

                (*ld).validcount = validcount;

                // line outside of bbox ?
                let bbox = (*ld).bbox;
                if bbox[BOXLEFT] > self.bbox[BOXRIGHT]
                    || bbox[BOXRIGHT] < self.bbox[BOXLEFT]
                    || bbox[BOXBOTTOM] > self.bbox[BOXTOP]
                    || bbox[BOXTOP] < self.bbox[BOXBOTTOM]
                {
                    continue;
                }

                // does linedef cross LOS ?
                let (v1, v2) = (*(*ld).v1, *(*ld).v2);
                let s1 = P_PointOnDivlineSide(v1.x, v1.y, &self.src);
                let s2 = P_PointOnDivlineSide(v2.x, v2.y, &self.src);

                if s1 == s2 {
                    continue;
                }

                // linedef crosses LOS (extended to infinity), now check if the
                // cross point lies within the finite LOS range.
                //
                let divl = divline_t {
                    x: v1.x,
                    y: v1.y,
                    dx: (*ld).dx,
                    dy: (*ld).dy,
                };

                let s1 = P_PointOnDivlineSide(self.src.x, self.src.y, &divl);
                let s2 = P_PointOnDivlineSide(self.dest.x, self.dest.y, &divl);

                if s1 == s2 {
                    continue;
                }

                // stop because it is not two sided anyway
                if (*ld).flags & MLF_TwoSided == 0 || (*ld).blocked {
                    return false;
                }

                // line explicitly blocks sight ?  (XDoom compatibility)
                if (*ld).flags & MLF_SightBlock != 0 {
                    return false;
                }

                // -AJA- 2001/11/11: closed Sliding door ?
                if !(*ld).slide_door.is_null()
                    && !(*(*ld).slide_door).s.see_through
                    && (*ld).slider_move.is_null()
                {
                    return false;
                }

                let front = (*seg).frontsector;
                let back = (*seg).backsector;

                assert!(!back.is_null());

                // compute intercept vector (fraction from 0 to 1)
                let den = divl.dy * self.src.dx - divl.dx * self.src.dy;

                // parallel ?
                // -AJA- probably can't happen due to the above Divline checks
                if f64::from(den.abs()) < 0.0001 {
                    continue;
                }

                let num = (divl.x - self.src.x) * divl.dy + (self.src.y - divl.y) * divl.dx;

                let frac = num / den;

                // too close to source ?
                if frac < 0.0001 {
                    continue;
                }

                let (ld_front, ld_back) = ((*ld).frontsector, (*ld).backsector);

                if (*front).f_h != (*back).f_h {
                    let openbottom = max((*ld_front).f_h, (*ld_back).f_h);
                    let slope = (openbottom - self.src_z) / frac;
                    if slope > self.bottom_slope {
                        self.bottom_slope = slope;
                    }
                }

                if (*front).c_h != (*back).c_h {
                    let opentop = min((*ld_front).c_h, (*ld_back).c_h);
                    let slope = (opentop - self.src_z) / frac;
                    if slope < self.top_slope {
                        self.top_slope = slope;
                    }
                }

                // did our slope range close up ?
                if self.top_slope <= self.bottom_slope {
                    return false;
                }

                // shouldn't be any more matching linedefs
                self.wall_icpts.push(wall_intercept_t {
                    frac,
                    sector: front,
                });
                return true;
            }
        }

        // LOS ray went completely passed the subsector
        true
    }

    /// Returns false if LOS is blocked by the given node, otherwise true.
    /// Note: extrafloors are not checked here.
    ///
    /// # Safety
    ///
    /// The level must be loaded, and have this node.
    unsafe fn CheckSightBSP(&mut self, bspnum: c_uint) -> bool {
        let mut bspnum = bspnum;

        // SAFETY: see above
        unsafe {
            while bspnum & NF_V5_SUBSECTOR == 0 {
                let node = nodes.add(bspnum as usize);
                let (div, children) = ((*node).div, (*node).children);

                // decide which side the src and dest points are on
                let s1 = P_PointOnDivlineSide(self.src.x, self.src.y, &div);
                let s2 = P_PointOnDivlineSide(self.dest.x, self.dest.y, &div);

                // If sides are different, we must recursively check both.
                // NOTE WELL: we do the source side first, so that subsectors are
                // visited in the correct order (closest -> furthest away).

                if s1 != s2 && !self.CheckSightBSP(children[s1 as usize]) {
                    return false;
                }

                bspnum = children[s2 as usize];
            }

            bspnum &= !NF_V5_SUBSECTOR;

            assert!(bspnum < numsubsectors as c_uint);

            let sub = subsectors.add(bspnum as usize);

            if (*(*sub).sector).exfloor_used > 0 {
                self.exfloors = true;
            }

            // when target subsector is reached, there are no more lines to
            // check, since we only check lines on the _far_ side of the
            // subsector and the target object is inside its subsector.

            if sub != self.dest_sub {
                return self.CrossSubsector(sub);
            }

            self.wall_icpts.push(wall_intercept_t {
                frac: 1.0,
                sector: (*sub).sector,
            });
        }

        true
    }

    /// Returns false if LOS is blocked by extrafloors, otherwise true.
    ///
    /// # Safety
    ///
    /// The level of the intercepts must be loaded.
    unsafe fn CheckSightIntercepts(&self, slope: f32) -> bool {
        let mut last_h = self.src_z;

        for icpt in &self.wall_icpts {
            let cur_h = self.src_z + slope * icpt.frac;

            // check all the sight gaps.
            // SAFETY: see above
            let is_open = unsafe {
                has_sight_gap(icpt.sector, |z1, z2| {
                    z1 <= last_h && last_h <= z2 && z1 <= cur_h && cur_h <= z2
                })
            };
            if !is_open {
                return false;
            }

            last_h = cur_h;
        }

        true
    }
}

fn max(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

fn min(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// Is there a gap between the extrafloors for which `is_open(floor, ceiling)` is
/// true?  Used instead of two loops in C++.
///
/// # Safety
///
/// The sector must exist.
unsafe fn has_sight_gap(sec: *const sector_t, is_open: impl Fn(f32, f32) -> bool) -> bool {
    // SAFETY: a sector has this number of gaps
    (0..unsafe { (*sec).sight_gap_num }).any(|j| {
        let gap = unsafe { *(*sec).sight_gaps.add(j as usize) };
        is_open(gap.f, gap.c)
    })
}

/// When the subsector is the same, we only need to check whether a
/// non-SeeThrough extrafloor gets in the way.
///
/// # Safety
///
/// Both objects must exist.
unsafe fn CheckSightSameSubsector(src_z: f32, src: *mut mobj_t, dest: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        let lower_z;
        let upper_z;

        if src_z < (*dest).z {
            lower_z = src_z;
            upper_z = (*dest).z;
        } else if src_z > (*dest).z + (*dest).height {
            lower_z = (*dest).z + (*dest).height;
            upper_z = src_z;
        } else {
            return true;
        }

        // check all the sight gaps.
        has_sight_gap((*(*src).subsector).sector, |z1, z2| {
            z1 <= lower_z && upper_z <= z2
        })
    }
}

/// The "eyes" of a thing is 75% of its height.
///
/// # Safety
///
/// The object must exist.
unsafe fn eye_height(src: *mut mobj_t) -> f32 {
    // SAFETY: see above
    unsafe {
        assert!(!(*src).info.is_null());
        (*src).z + (*src).height * (*(*src).info).viewheight
    }
}

/// The common part of `P_CheckSight` and `P_CheckSightToPoint`: everything except
/// the slopes, and the angle and box which [`look`](sight_info_t::look) sets.
///
/// # Safety
///
/// The object must exist.
unsafe fn new_sight(src: *mut mobj_t, x: f32, y: f32, dest_sub: *mut subsector_t) -> sight_info_t {
    // SAFETY: see above
    let (src_x, src_y) = unsafe { ((*src).x, (*src).y) };
    sight_info_t {
        src: divline_t {
            x: src_x,
            y: src_y,
            dx: x - src_x,
            dy: y - src_y,
        },
        // SAFETY: see above
        src_z: unsafe { eye_height(src) },
        dest: vec2_t { x, y },
        dest_sub,
        angle: 0,
        top_slope: 0.0,
        bottom_slope: 0.0,
        bbox: [0.0; 4],
        exfloors: false,
        wall_icpts: Vec::new(),
    }
}

impl sight_info_t {
    /// The other common part: the first pass through the BSP.
    ///
    /// # Safety
    ///
    /// The level must be loaded.
    unsafe fn look(&mut self) -> bool {
        self.angle = R_PointToAngle(self.src.x, self.src.y, self.dest.x, self.dest.y);

        self.bbox[BOXLEFT] = min(self.src.x, self.dest.x);
        self.bbox[BOXRIGHT] = max(self.src.x, self.dest.x);
        self.bbox[BOXBOTTOM] = min(self.src.y, self.dest.y);
        self.bbox[BOXTOP] = max(self.src.y, self.dest.y);

        // initial pass -- check for basic blockage & create intercepts
        // SAFETY: see above
        unsafe { self.CheckSightBSP(root_node) }
    }
}

/// # Safety
///
/// Both objects must exist, in the level which is loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CheckSight(src: *mut mobj_t, dest: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe {
        // -ACB- 1998/07/20 t2 is Invisible, t1 cannot possibly see it.
        if (*dest).visibility == INVISIBLE {
            return false;
        }

        // First check for trivial rejection.

        assert!(!(*src).subsector.is_null());
        assert!(!(*dest).subsector.is_null());

        // An unobstructed LOS is possible.
        // Now look from eyes of t1 to any part of t2.

        validcount += 1;

        let mut sight_I = new_sight(src, (*dest).x, (*dest).y, (*dest).subsector);

        sight_I.bottom_slope = (*dest).z - sight_I.src_z;
        sight_I.top_slope = sight_I.bottom_slope + (*dest).height;

        // destination out of object's DDF slope range ?
        let dist_a = P_ApproxDistance_2D(sight_I.src.dx, sight_I.src.dy);
        let sight_slope = (*(*src).info).sight_slope;

        if sight_I.top_slope < dist_a * -sight_slope {
            return false;
        }

        if sight_I.bottom_slope > dist_a * sight_slope {
            return false;
        }

        // -AJA- handle the case where no linedefs are crossed
        if ptr::eq((*src).subsector, (*dest).subsector) {
            return CheckSightSameSubsector(sight_I.src_z, src, dest);
        }

        if !sight_I.look() {
            return false;
        }

        // no extrafloors encountered ?  Then the checks made by
        // CheckSightBSP are sufficient.  (-AJA- double check this)
        //
        if !sight_I.exfloors {
            return true;
        }

        // Enter the HackMan...  The new sight code only tests LOS to one
        // destination height.  (The old code kept track of angles -- but
        // this approach is not well suited for extrafloors).  The number of
        // points we test depends on the destination: 5 for players, 3 for
        // monsters, 1 for everything else.

        let parts: &[f32] = if !(*dest).player.is_null() {
            &[0.0, 0.25, 0.50, 0.75, 1.0]
        } else if (*dest).extendedflags & EF_MONSTER != 0 {
            &[0.0, 0.5, 1.0]
        } else {
            &[0.5]
        };

        // use intercepts to check extrafloor heights
        //
        for part in parts {
            let slope = (*dest).z + (*dest).height * part - sight_I.src_z;

            if slope > sight_I.top_slope || slope < sight_I.bottom_slope {
                continue;
            }

            if sight_I.CheckSightIntercepts(slope) {
                return true;
            }
        }
    }

    false
}

/// # Safety
///
/// The object must exist, in the level which is loaded.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CheckSightToPoint(src: *mut mobj_t, x: f32, y: f32, z: f32) -> bool {
    // SAFETY: see above
    unsafe {
        let dest_sub = R_PointInSubsector(x, y);

        if ptr::eq(dest_sub, (*src).subsector) {
            return true;
        }

        validcount += 1;

        let mut sight_I = new_sight(src, x, y, dest_sub);

        sight_I.bottom_slope = z - 1.0 - sight_I.src_z;
        sight_I.top_slope = z + 1.0 - sight_I.src_z;

        if !sight_I.look() {
            return false;
        }

        if !sight_I.exfloors {
            return true;
        }

        let slope = z - sight_I.src_z;

        if slope > sight_I.top_slope || slope < sight_I.bottom_slope {
            return false;
        }

        sight_I.CheckSightIntercepts(slope)
    }
}

/// Quickly check that object t1 can vertically see object t2.  Only
/// takes extrafloors into account.  Mainly used so that archviles
/// don't resurrect monsters that are completely out of view in another
/// vertical region.  Returns true if sight possible, false otherwise.
///
/// # Safety
///
/// Both objects must exist.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn P_CheckSightApproxVert(src: *mut mobj_t, dest: *mut mobj_t) -> bool {
    // SAFETY: see above
    unsafe { CheckSightSameSubsector(eye_height(src), src, dest) }
}
