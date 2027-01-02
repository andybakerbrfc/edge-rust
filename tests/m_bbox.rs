//! Unit tests for `src/m_bbox.rs`.

use edge::m_bbox::{BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP, M_AddToBox, M_ClearBox};

#[test]
fn a_box_contains_all_points() {
    let mut bbox = [0.0; 4];
    M_ClearBox(&mut bbox);
    M_AddToBox(&mut bbox, 5.0, -2.0);
    assert_eq!(bbox, [-2.0, -2.0, 5.0, 5.0]);

    M_AddToBox(&mut bbox, -1.0, 7.0);
    M_AddToBox(&mut bbox, 0.0, 0.0);
    assert_eq!((bbox[BOXLEFT], bbox[BOXRIGHT]), (-1.0, 5.0));
    assert_eq!((bbox[BOXBOTTOM], bbox[BOXTOP]), (-2.0, 7.0));
}
