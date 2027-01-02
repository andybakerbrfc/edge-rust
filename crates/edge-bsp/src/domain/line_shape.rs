use edge_core::domain::SectorId;

use crate::domain::{Bounds, Point};

/// Where a line is, and what is on both sides of it (part of `line_t`).
#[derive(Clone, Debug, PartialEq)]
pub struct LineShape {
    // Vertices, from v1 to v2.
    pub start: Point,
    pub end: Point,
    // Precalculated v2 - v1 for side checking.
    pub dx: f32,
    pub dy: f32,
    pub length: f32,
    /// Neat. Another bounding box, for the extent of the LineDef.
    pub bounds: Bounds,
    /// To aid move clipping.
    pub slope: LineSlope,
    // Front and back sector.
    // Note: kinda redundant (could be retrieved from sidedefs), but it
    // simplifies the code.
    pub front: SectorId,
    pub back: Option<SectorId>,
}

/// Move clipping aid for LineDefs. (`slopetype_t`)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineSlope {
    Horizontal,
    Vertical,
    Positive,
    Negative,
}

impl LineShape {
    /// Part of `ComputeLinedefData`
    pub fn new(start: Point, end: Point, front: SectorId, back: Option<SectorId>) -> LineShape {
        let (dx, dy) = (end.x - start.x, end.y - start.y);
        let slope = if dx == 0.0 {
            LineSlope::Vertical
        } else if dy == 0.0 {
            LineSlope::Horizontal
        } else if dy / dx > 0.0 {
            LineSlope::Positive
        } else {
            LineSlope::Negative
        };
        LineShape {
            start,
            end,
            dx,
            dy,
            length: Point::default().distance(Point::new(dx, dy)),
            bounds: Bounds::around([start, end]),
            slope,
            front,
            back,
        }
    }
}
