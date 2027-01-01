//! Unit tests for `src/domain/bounds.rs`.

use edge_bsp::domain::{Bounds, Point};

#[test]
fn a_box_contains_all_points() {
    let bounds = Bounds::around([Point::new(8.0, -2.0), Point::new(-4.0, 6.0)]);
    assert_eq!(bounds, Bounds { left: -4.0, bottom: -2.0, right: 8.0, top: 6.0 });
    assert_eq!(bounds.middle(), Point::new(2.0, 2.0));
    assert_eq!([bounds.width(), bounds.height()], [12.0, 8.0]);
}
