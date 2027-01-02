//! Unit tests for `src/play/p_maputl.rs`.

use std::ffi::c_uint;

use crate::world::{extrafloor, line, linetype, mobj, sector, subsector};
use edge::m_math::vec2_t;
use edge::play::constants::{ST_HORIZONTAL, ST_NEGATIVE, ST_POSITIVE, ST_VERTICAL};
use edge::play::ddf::line::{
    EXFL_Flooder, EXFL_Liquid, EXFL_NoShade, EXFL_Present, EXFL_SeeThrough, EXFL_Thick, EXFL_Water,
    extrafloordef_c, linetype_c,
};
use edge::play::ddf::thing::{EF_WATERWALKER, MF_CORPSE, MF_SOLID, MF_SPECIAL};
use edge::play::p_maputl::{
    ONCEILINGZ, ONFLOORZ, P_AddExtraFloor, P_ApproxDistance_2D, P_ApproxDistance_3D, P_ApproxSlope,
    P_BoxOnDivLineSide, P_BoxOnLineSide, P_ComputeGaps, P_ComputeIntersection, P_ComputeThingGap,
    P_ExtraFloorFits, P_FindThingGap, P_FloodExtraFloors, P_PointOnDivlineSide,
    P_RecomputeGapsAroundSector, P_ThingsOnLine, exfloor_fit_e, slider_move_t,
};
use edge::play::r_defs::{divline_t, extrafloor_t, sector_t, subsector_t, vgap_t};

unsafe extern "C" {
    static mut root_node: c_uint;
    static mut subsectors: *mut subsector_t;

}

#[test]
fn the_distance_is_the_longest_side_and_half_the_other() {
    assert_eq!(P_ApproxDistance_2D(10.0, 4.0), 12.0);
    assert_eq!(P_ApproxDistance_2D(-4.0, -10.0), 12.0);
    assert_eq!(P_ApproxDistance_2D(0.0, 0.0), 0.0);
}

#[test]
fn the_height_is_added_in_the_same_way() {
    assert_eq!(P_ApproxDistance_3D(10.0, 4.0, -2.0), 13.0);
    assert_eq!(P_ApproxDistance_3D(10.0, 4.0, -100.0), 106.0);
}

#[test]
fn a_point_is_in_front_of_a_line_or_behind_it() {
    let side = |(x, y), (dx, dy)| {
        P_PointOnDivlineSide(
            x,
            y,
            &divline_t {
                x: 10.0,
                y: 20.0,
                dx,
                dy,
            },
        )
    };
    // north, south, east and west
    assert_eq!(
        [side((15.0, 0.0), (0.0, 8.0)), side((5.0, 0.0), (0.0, 8.0))],
        [0, 1]
    );
    assert_eq!(
        [
            side((15.0, 0.0), (0.0, -8.0)),
            side((5.0, 0.0), (0.0, -8.0))
        ],
        [1, 0]
    );
    assert_eq!(
        [side((0.0, 15.0), (8.0, 0.0)), side((0.0, 25.0), (8.0, 0.0))],
        [0, 1]
    );
    assert_eq!(
        [
            side((0.0, 15.0), (-8.0, 0.0)),
            side((0.0, 25.0), (-8.0, 0.0))
        ],
        [1, 0]
    );
    // north-east: decided by the signs, and by the products
    assert_eq!(
        [
            side((15.0, 15.0), (8.0, 8.0)),
            side((5.0, 25.0), (8.0, 8.0))
        ],
        [0, 1]
    );
    assert_eq!(
        [
            side((15.0, 24.0), (8.0, 8.0)),
            side((15.0, 26.0), (8.0, 8.0))
        ],
        [0, 1]
    );
}

#[test]
fn a_slope_over_no_distance_is_limited() {
    assert_eq!(P_ApproxSlope(10.0, 4.0, 6.0), 0.5);
    assert_eq!(P_ApproxSlope(0.0, 0.0, 2.0), 64.0);
}

#[test]
fn lines_intersect_in_one_point() {
    let cross = |dx, dy| {
        let div = divline_t {
            x: 10.0,
            y: 20.0,
            dx,
            dy,
        };
        let (mut x, mut y) = (0.0, 0.0);
        P_ComputeIntersection(&div, 6.0, 20.0, 14.0, 24.0, &mut x, &mut y);
        (x, y)
    };
    assert_eq!(cross(0.0, 8.0), (10.0, 22.0));
    assert_eq!(cross(8.0, 0.0), (6.0, 20.0));
    // the line y = x + 10
    assert_eq!(cross(8.0, 8.0), (14.0, 24.0));
}

#[test]
fn a_box_is_on_one_side_of_a_line_or_on_both() {
    // top, bottom, left, right
    let boxes = [
        [4.0, 2.0, 2.0, 4.0],
        [-2.0, -4.0, -4.0, -2.0],
        [1.0, -1.0, -1.0, 1.0],
    ];
    let corners = [
        [-2.0, -4.0, 2.0, 4.0],
        [4.0, 2.0, -4.0, -2.0],
        [1.0, -1.0, -1.0, 1.0],
    ];
    for (slopetype, (dx, dy), boxes, expected) in [
        (ST_HORIZONTAL, (8.0, 0.0), boxes, [1, 0, -1]),
        (ST_HORIZONTAL, (-8.0, 0.0), boxes, [0, 1, -1]),
        (ST_VERTICAL, (0.0, 8.0), boxes, [0, 1, -1]),
        (ST_VERTICAL, (0.0, -8.0), boxes, [1, 0, -1]),
        (ST_POSITIVE, (8.0, 8.0), corners, [0, 1, -1]),
        (ST_NEGATIVE, (8.0, -8.0), boxes, [1, 0, -1]),
    ] {
        let mut v1 = vec2_t { x: 0.0, y: 0.0 };
        let mut ld = line();
        (ld.v1, ld.dx, ld.dy, ld.slopetype) = (&mut v1, dx, dy, slopetype);
        let div = divline_t {
            x: 0.0,
            y: 0.0,
            dx,
            dy,
        };
        // SAFETY: the line and its vertex exist
        let sides = boxes.map(|b| unsafe { P_BoxOnLineSide(&b, &*ld) });
        assert_eq!(sides, expected, "line ({dx}, {dy})");
        assert_eq!(
            boxes.map(|b| P_BoxOnDivLineSide(&b, &div)),
            expected,
            "div ({dx}, {dy})"
        );
    }
}

#[test]
fn a_thing_takes_the_best_gap() {
    let find = |gaps: &[(f32, f32)], z1, z2| {
        let gaps: Vec<_> = gaps.iter().map(|&(f, c)| vgap_t { f, c }).collect();
        // SAFETY: the number is right
        unsafe { P_FindThingGap(gaps.as_ptr(), gaps.len() as i32, z1, z2) }
    };
    assert_eq!(find(&[], 0.0, 56.0), -1);
    // the only one, although it is too small
    assert_eq!(find(&[(0.0, 8.0)], 0.0, 56.0), 0);
    let gaps = [(0.0, 64.0), (72.0, 80.0), (100.0, 200.0), (300.0, 400.0)];
    // fits without moving
    assert_eq!(find(&gaps, 110.0, 166.0), 2);
    // the closest in which it fits
    assert_eq!(find(&gaps, 60.0, 116.0), 2);
    assert_eq!(find(&gaps, 40.0, 96.0), 0);
    // the only one in which it fits
    assert_eq!(find(&gaps[..2], 72.0, 128.0), 0);
    // none fits: the closest
    assert_eq!(find(&gaps, 290.0, 490.0), 3);
}

/// A sector from 0 to 200 with solid extrafloors, from the lowest to the
/// highest.  They must be kept as long as the sector.
struct Floors {
    sec: Box<sector_t>,
    controls: Vec<Box<sector_t>>,
    _parts: Vec<Box<dyn std::any::Any>>,
    list: Vec<*mut extrafloor_t>,
}

/// Each floor has a bottom, a top and a type.
fn floors(floors: &[(f32, f32, i32)], is_liquid: bool) -> Floors {
    let mut sec = sector();
    (sec.f_h, sec.c_h) = (0.0, 200.0);
    let (mut controls, mut list) = (Vec::new(), Vec::new());
    let mut parts: Vec<Box<dyn std::any::Any>> = Vec::new();
    for &(bottom_h, top_h, r#type) in floors {
        let (mut control, mut ld) = (sector(), line());
        let r#type = EXFL_Present | EXFL_Thick | r#type;
        let info = Box::new(extrafloordef_c { r#type, control: 0 });
        ld.frontsector = &mut *control;
        let mut ef = extrafloor();
        (ef.bottom_h, ef.top_h, ef.ef_info, ef.ef_line) = (bottom_h, top_h, &*info, &mut *ld);
        list.push(&raw mut *Box::leak(ef));
        controls.push(control);
        parts.push(info);
        parts.push(ld);
    }
    for pair in list.windows(2) {
        // SAFETY: both were made above
        unsafe { ((*pair[0]).higher, (*pair[1]).lower) = (pair[1], pair[0]) };
    }
    let (bottom, top) = (list[0], *list.last().unwrap());
    if is_liquid {
        (sec.bottom_liq, sec.top_liq) = (bottom, top);
    } else {
        (sec.bottom_ef, sec.top_ef) = (bottom, top);
    }
    Floors {
        sec,
        controls,
        _parts: parts,
        list,
    }
}

/// The nominal height, the floor and the ceiling of a thing of height 56.
fn gap(sec: &sector_t, z: f32, extendedflags: i32) -> (f32, f32, f32) {
    let mut mo = mobj();
    (mo.height, mo.extendedflags) = (56.0, extendedflags);
    let (mut f, mut c) = (0.0, 0.0);
    // SAFETY: everything exists
    let z = unsafe { P_ComputeThingGap(&*mo, sec, z, &mut f, &mut c) };
    (z, f, c)
}

#[test]
fn a_thing_stands_on_or_below_an_extrafloor() {
    let level = floors(&[(64.0, 72.0, 0)], false);
    assert_eq!(gap(&level.sec, ONFLOORZ, 0), (0.0, 0.0, 64.0));
    assert_eq!(gap(&level.sec, ONCEILINGZ, 0), (144.0, 72.0, 200.0));
    assert_eq!(gap(&level.sec, 80.0, 0), (80.0, 72.0, 200.0));
}

#[test]
fn a_thing_in_a_closed_sector_has_no_space() {
    let mut sec = sector();
    (sec.f_h, sec.c_h) = (16.0, 16.0);
    assert_eq!(gap(&sec, ONFLOORZ, 0), (16.0, 16.0, 16.0));
}

#[test]
fn only_some_things_walk_on_water() {
    let level = floors(&[(0.0, 30.0, EXFL_Water)], true);
    assert_eq!(gap(&level.sec, ONFLOORZ, 0), (0.0, 0.0, 200.0));
    assert_eq!(gap(&level.sec, 30.0, EF_WATERWALKER), (30.0, 30.0, 200.0));
}

#[test]
fn a_line_is_open_where_both_sectors_are() {
    let mut front = floors(&[(64.0, 72.0, 0)], false);
    let mut back = floors(&[(100.0, 110.0, EXFL_SeeThrough)], false);
    back.sec.f_h = 24.0;
    let empty = vgap_t { f: 0.0, c: 0.0 };
    let (mut gaps, mut sight_gaps) = ([empty; 4], [empty; 4]);
    let mut ld = line();
    (ld.frontsector, ld.backsector) = (&mut *front.sec, &mut *back.sec);
    ld.gaps = gaps.as_mut_ptr();
    let ld: *mut _ = &mut *ld;
    let mut lines = [ld];
    (back.sec.linecount, back.sec.lines) = (1, lines.as_mut_ptr());
    back.sec.sight_gaps = sight_gaps.as_mut_ptr();
    let (front, back): (*mut sector_t, *mut sector_t) = (&mut *front.sec, &mut *back.sec);

    // SAFETY: everything exists until the end
    unsafe {
        ((*ld).frontsector, (*ld).backsector) = (front, back);
        let found = |gaps: *const vgap_t, num: i16| -> Vec<_> {
            (0..num as usize)
                .map(|i| ((*gaps.add(i)).f, (*gaps.add(i)).c))
                .collect()
        };
        P_RecomputeGapsAroundSector(back);
        assert!(!(*ld).blocked);
        let open = found((*ld).gaps, (*ld).gap_num);
        assert_eq!(open, [(24.0, 64.0), (72.0, 100.0), (110.0, 200.0)]);
        // the extrafloor can be seen through
        assert_eq!(
            found((*back).sight_gaps, (*back).sight_gap_num),
            [(24.0, 200.0)]
        );

        // closed like a door
        (*back).c_h = 24.0;
        P_RecomputeGapsAroundSector(back);
        assert!(!(*ld).blocked);
        assert_eq!((*back).sight_gap_num, 0);
        (*back).f_h = -8.0;
        (*back).c_h = 0.0;
        P_RecomputeGapsAroundSector(back);
        assert!((*ld).blocked);
        assert_eq!((*ld).gap_num, 0);
    }
}

#[test]
fn a_new_extrafloor_must_fit() {
    use exfloor_fit_e::{EXFIT_Ok, EXFIT_StuckInCeiling};
    use exfloor_fit_e::{EXFIT_StuckInExtraFloor, EXFIT_StuckInFloor};

    let level = floors(&[(64.0, 72.0, 0), (100.0, 110.0, 0)], false);
    // SAFETY: the sector exists
    let fits = |z1, z2| unsafe { P_ExtraFloorFits(&*level.sec, z1, z2) };
    assert_eq!(fits(72.0, 80.0), EXFIT_Ok);
    assert_eq!(fits(190.0, 201.0), EXFIT_StuckInCeiling);
    assert_eq!(fits(-1.0, 10.0), EXFIT_StuckInFloor);
    assert_eq!(fits(60.0, 65.0), EXFIT_StuckInExtraFloor);
    // as in C++, the highest one is not checked
    assert_eq!(fits(100.0, 105.0), EXFIT_Ok);
}

#[test]
fn light_falls_through_the_extrafloors_below() {
    let light = |types: [i32; 3]| {
        let mut level = floors(
            &[
                (10.0, 20.0, types[0]),
                (40.0, 50.0, types[1]),
                (70.0, 80.0, types[2]),
            ],
            false,
        );
        let sec: *mut sector_t = &mut *level.sec;
        // SAFETY: everything exists until the end
        unsafe {
            P_FloodExtraFloors(sec);
            assert!(std::ptr::eq((*sec).p, &raw const (*sec).props));
            [0, 1, 2].map(|i| {
                let p = (*level.list[i]).p;
                level
                    .controls
                    .iter()
                    .position(|c| std::ptr::eq(p, &c.props))
                    .unwrap()
            })
        }
    };
    // each has its own
    assert_eq!(light([0, 0, 0]), [0, 1, 2]);
    // the highest one is used for all below
    assert_eq!(light([0, 0, EXFL_Flooder]), [2, 2, 2]);
    // without shade, it is the same as above
    assert_eq!(light([0, EXFL_NoShade, 0]), [0, 2, 2]);
}

#[test]
fn new_extrafloors_are_sorted_by_height() {
    for is_liquid in [false, true] {
        let empty = *extrafloor();
        let mut room = [empty; 3];
        let mut sec = sector();
        (sec.f_h, sec.c_h) = (0.0, 200.0);
        (sec.exfloor_max, sec.exfloor_first) = (3, room.as_mut_ptr());
        let sec: *mut sector_t = &mut *sec;

        let mut special = linetype();
        let special: *mut linetype_c = &mut *special;
        let heights = [100.0, 20.0, 60.0];
        let mut controls = [sector(), sector(), sector()];
        let mut lines = [line(), line(), line()];
        // SAFETY: everything exists until the end
        unsafe {
            (*special).ef.r#type =
                EXFL_Present | EXFL_Thick | if is_liquid { EXFL_Liquid } else { 0 };
            for ((control, ld), height) in controls.iter_mut().zip(&mut lines).zip(heights) {
                (control.f_h, control.c_h) = (height, height + 10.0);
                (ld.frontsector, ld.special) = (&mut **control, special);
                P_AddExtraFloor(sec, &mut **ld);
            }

            let (bottom, top, other) = if is_liquid {
                ((*sec).bottom_liq, (*sec).top_liq, (*sec).bottom_ef)
            } else {
                ((*sec).bottom_ef, (*sec).top_ef, (*sec).bottom_liq)
            };
            assert!(other.is_null());
            let (mut up, mut down) = (Vec::new(), Vec::new());
            let mut ef = bottom;
            while !ef.is_null() {
                up.push(((*ef).bottom_h, (*ef).top_h));
                ef = (*ef).higher;
            }
            let mut ef = top;
            while !ef.is_null() {
                down.push((*ef).bottom_h);
                ef = (*ef).lower;
            }
            assert_eq!(up, [(20.0, 30.0), (60.0, 70.0), (100.0, 110.0)]);
            assert_eq!(down, [100.0, 60.0, 20.0]);
            assert_eq!((*sec).exfloor_used, 3);
        }
    }
}

#[test]
fn a_sliding_door_is_open_after_a_part_of_its_way() {
    let (mut front, mut back, door) = (sector(), sector(), linetype());
    (front.c_h, back.c_h) = (128.0, 128.0);
    let mut gaps = [vgap_t { f: 0.0, c: 0.0 }; 4];
    let mut ld = line();
    (ld.frontsector, ld.backsector, ld.gaps) = (&mut *front, &mut *back, gaps.as_mut_ptr());
    ld.slide_door = &*door;

    // SAFETY: everything exists
    unsafe { P_ComputeGaps(&mut *ld) };
    assert_eq!(ld.gap_num, 0);

    for (direction, opening, gap_num) in [
        (1, 31.0, 0),
        (1, 32.0, 1),
        (0, 0.0, 1),
        (-1, 47.0, 0),
        (-1, 48.0, 1),
    ] {
        // SAFETY: valid with zeroes
        let mut smov: slider_move_t = unsafe { std::mem::zeroed() };
        (smov.direction, smov.opening, smov.target) = (direction, opening, 64.0);
        ld.slider_move = &mut smov;
        // SAFETY: everything exists
        unsafe { P_ComputeGaps(&mut *ld) };
        assert_eq!(
            ld.gap_num, gap_num,
            "direction {direction}, opening {opening}"
        );
    }
}

#[test]
fn only_things_which_block_are_on_a_line() {
    let (mut v1, mut ld) = (vec2_t { x: 0.0, y: 0.0 }, line());
    (ld.v1, ld.dx, ld.slopetype) = (&mut v1, 64.0, ST_HORIZONTAL);

    for (y, flags, expected) in [
        (0.0, MF_SOLID, true),
        (0.0, 0, true),
        (40.0, MF_SOLID, false),
        (0.0, MF_CORPSE, false),
        (0.0, MF_CORPSE | MF_SOLID, true),
        (0.0, MF_SOLID | MF_SPECIAL, false),
    ] {
        let (mut mo, mut sub) = (mobj(), subsector());
        (mo.y, mo.radius, mo.flags) = (y, 16.0, flags);
        sub.thinglist = &mut *mo;
        // SAFETY: a level of one subsector.  No other test uses these globals.
        let is_blocked = unsafe {
            (root_node, subsectors) = (1 << 31, &mut *sub);
            P_ThingsOnLine(&*ld)
        };
        assert_eq!(is_blocked, expected, "y {y}, flags {flags}");
    }
}
