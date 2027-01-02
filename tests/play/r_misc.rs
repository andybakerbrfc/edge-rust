//! Unit tests for `src/play/r_misc.rs`.
//!
//! The gameplay tests check how points are found in a level.

use std::ptr;

use crate::world::zeroed;
use edge::play::constants::{ANG90, ANG180, ANG270};
use edge::play::r_defs::{extrafloor_t, region_properties_t, sector_t, subsector_t};
use edge::play::r_misc::{R_PointGetProps, R_PointToAngle, R_PointToDist};

#[test]
fn angles_go_round_in_eight_steps() {
    let step = ANG90 / 2;
    let points = [
        (1.0, 0.0, 0),
        (5.0, 5.0, step),
        (0.0, 1.0, ANG90),
        (-5.0, 5.0, ANG90 + step),
        (-1.0, 0.0, ANG180),
        (-5.0, -5.0, ANG180 + step),
        (0.0, -1.0, ANG270),
        (5.0, -5.0, ANG270 + step),
    ];
    for (x, y, expected) in points {
        let angle = R_PointToAngle(100.0, 200.0, 100.0 + x, 200.0 + y);
        let difference = angle.wrapping_sub(expected) as i32;
        assert!(difference.abs() < 1000, "({x}, {y}): {angle:#x}");
    }
    assert_eq!(R_PointToAngle(3.0, 4.0, 3.0, 4.0), 0);
}

#[test]
fn distances_do_not_depend_on_the_direction() {
    assert_eq!(R_PointToDist(1.0, 2.0, 1.0, -5.0), 7.0);
    assert_eq!(R_PointToDist(1.0, 2.0, 9.0, 2.0), 8.0);
    for (x, y) in [(3.0, 4.0), (-4.0, 3.0), (-3.0, -4.0)] {
        assert!((R_PointToDist(0.0, 0.0, x, y) - 5.0).abs() < 0.0001);
    }
}

#[test]
fn a_height_belongs_to_the_region_below_the_next_floor() {
    let mut regions: [region_properties_t; 4] = std::array::from_fn(|_| *zeroed());
    let [sector_p, low_p, liquid_p, high_p] = regions.each_mut().map(ptr::from_mut);
    let floor = |bottom_h, top_h, p| {
        let mut floor: Box<extrafloor_t> = zeroed();
        (floor.bottom_h, floor.top_h, floor.p) = (bottom_h, top_h, p);
        floor
    };
    let mut high = floor(100.0, 120.0, high_p);
    let mut low = floor(40.0, 60.0, low_p);
    let mut liquid = floor(60.0, 80.0, liquid_p);
    low.higher = &mut *high;

    let mut sector: Box<sector_t> = zeroed();
    (sector.f_h, sector.c_h, sector.p) = (0.0, 200.0, sector_p);
    (sector.bottom_ef, sector.bottom_liq) = (&mut *low, &mut *liquid);
    let mut sub: Box<subsector_t> = zeroed();
    sub.sector = &mut *sector;

    // SAFETY: the subsector and its sector exist
    let mut region = |z| unsafe { R_PointGetProps(&mut *sub, z) };
    assert_eq!(region(10.0), low_p);
    assert_eq!(region(70.0), liquid_p);
    assert_eq!(region(110.0), high_p);
    assert_eq!(region(150.0), sector_p);

    // a liquid inside a solid floor is ignored
    liquid.bottom_h = 50.0;
    assert_eq!(region(70.0), high_p);
}
