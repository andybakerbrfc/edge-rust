//! Unit tests for `src/play/p_sight.rs`.
//!
//! Sight through more than one subsector needs a loaded level.  The gameplay
//! tests check it, and `extrafloors` also with a second floor.

use crate::world::{mobj, mobjtype, sector, subsector};
use edge::play::p_sight::P_CheckSightApproxVert;
use edge::play::r_defs::vgap_t;

/// Does an object at `from` see one of height 56 at `to`, with a second floor
/// from 64 to 72?
fn sees(from: f32, to: f32) -> bool {
    let (mut sec, mut sub, info) = (sector(), subsector(), mobjtype());
    let mut gaps = [vgap_t { f: 0.0, c: 64.0 }, vgap_t { f: 72.0, c: 200.0 }];
    (sec.sight_gap_num, sec.sight_gaps) = (2, gaps.as_mut_ptr());
    sub.sector = &mut *sec;

    let (mut src, mut dest) = (mobj(), mobj());
    for (mo, z) in [(&mut src, from), (&mut dest, to)] {
        (mo.subsector, mo.z, mo.height) = (&mut *sub, z, 56.0);
        // its eyes are at its feet, as every number in the definition is 0
        mo.info = &*info;
    }
    // SAFETY: everything exists
    unsafe { P_CheckSightApproxVert(&mut *src, &mut *dest) }
}

#[test]
fn a_second_floor_blocks_the_sight_up_and_down() {
    assert!(!sees(0.0, 72.0));
    assert!(!sees(72.0, 0.0));
}

#[test]
fn things_on_the_same_side_of_the_second_floor_are_visible() {
    // the eyes are beside the other one
    assert!(sees(10.0, 0.0));
    // below and above it
    assert!(sees(0.0, 5.0));
    assert!(sees(140.0, 72.0));
    assert!(sees(72.0, 100.0));
}
