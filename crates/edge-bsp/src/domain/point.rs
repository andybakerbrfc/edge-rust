use edge_core::domain::Angle;

/// A point on the map, without a height (`vec2_t` and `vertex_t`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Point {
        Point { x, y }
    }

    /// `R_PointToDist`.  The result can differ a little from the exact distance, as
    /// in C++.
    pub fn distance(self, other: Point) -> f32 {
        let dx = (other.x - self.x).abs();
        let dy = (other.y - self.y).abs();
        if dx == 0.0 {
            return dy;
        } else if dy == 0.0 {
            return dx;
        }
        let (long, short) = if dy > dx { (dy, dx) } else { (dx, dy) };
        let angle = Angle(Angle::arc_tangent(short / long).0.wrapping_add(Angle::QUARTER.0));
        // use as cosine
        long / angle.sine()
    }
}
