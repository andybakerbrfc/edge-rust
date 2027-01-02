//! Unit tests for `src/domain/node.rs`.

use edge_bsp::domain::{DividingLine, Point};

#[test]
fn the_right_side_is_in_front() {
    let sides = |dx, dy| {
        let line = DividingLine { x: 0.0, y: 0.0, dx, dy };
        [Point::new(5.0, -1.0), Point::new(-5.0, 1.0)].map(|point| line.side(point))
    };
    assert_eq!(sides(0.0, 1.0), [0, 1]);
    assert_eq!(sides(0.0, -1.0), [1, 0]);
    assert_eq!(sides(1.0, 0.0), [0, 1]);
    assert_eq!(sides(-1.0, 0.0), [1, 0]);
    assert_eq!(sides(1.0, 1.0), [0, 1]);
}
