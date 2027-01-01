//! Unit tests for `src/domain/line_shape.rs`.

use edge_bsp::domain::{LineShape, LineSlope, Point};
use edge_core::domain::SectorId;

#[test]
fn the_slope_depends_on_the_direction() {
    let slope = |x, y| {
        LineShape::new(Point::new(1.0, 1.0), Point::new(x, y), SectorId(0), None).slope
    };
    assert_eq!(slope(1.0, 5.0), LineSlope::Vertical);
    assert_eq!(slope(5.0, 1.0), LineSlope::Horizontal);
    assert_eq!(slope(-3.0, -3.0), LineSlope::Positive);
    assert_eq!(slope(-3.0, 5.0), LineSlope::Negative);
}
