use crate::domain::Point;

/// A bounding box (`float bbox[4]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub left: f32,
    pub bottom: f32,
    pub right: f32,
    pub top: f32,
}

impl Bounds {
    /// It contains nothing yet (`M_ClearBox`).
    pub const EMPTY: Bounds =
        Bounds { left: f32::MAX, bottom: f32::MAX, right: -f32::MAX, top: -f32::MAX };

    /// The smallest box around these points.
    pub fn around(points: impl IntoIterator<Item = Point>) -> Bounds {
        let mut bounds = Bounds::EMPTY;
        for point in points {
            bounds.add(point);
        }
        bounds
    }

    /// `M_AddToBox`
    pub fn add(&mut self, point: Point) {
        self.left = self.left.min(point.x);
        self.right = self.right.max(point.x);
        self.bottom = self.bottom.min(point.y);
        self.top = self.top.max(point.y);
    }

    pub fn middle(&self) -> Point {
        Point::new((self.right + self.left) / 2.0, (self.top + self.bottom) / 2.0)
    }

    pub fn width(&self) -> f32 {
        self.right - self.left
    }

    pub fn height(&self) -> f32 {
        self.top - self.bottom
    }
}
