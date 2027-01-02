//! Unit tests for `src/domain/point.rs`.

use edge_bsp::domain::Point;

#[test]
fn distances_are_nearly_exact() {
    let distance = Point::new(1.0, 2.0).distance(Point::new(4.0, -2.0));
    assert!((distance - 5.0).abs() < 1e-4);
    assert_eq!(Point::new(1.0, 2.0).distance(Point::new(1.0, -6.0)), 8.0);
}
