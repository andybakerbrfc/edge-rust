use edge_core::domain::SubsectorId;

use crate::domain::{Bounds, Point};

/// BSP node. (`node_t`)
#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub division: DividingLine,
    /// `div_len`
    pub length: f32,
    /// What is in front of the line (right), and behind it (left).
    pub children: [NodeChild; 2],
    /// Bounding boxes for this node.
    pub bounds: [Bounds; 2],
}

/// Half of a node.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NodeChild {
    /// It is divided again, by the node with this number.
    Node(usize),
    /// bit NF_V5_SUBSECTOR set for a subsector.
    Subsector(SubsectorId),
}

/// Partition line. (`divline_t`)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DividingLine {
    pub x: f32,
    pub y: f32,
    pub dx: f32,
    pub dy: f32,
}

impl Node {
    pub fn new(division: DividingLine, children: [NodeChild; 2], bounds: [Bounds; 2]) -> Node {
        let length = Point::default().distance(Point::new(division.dx, division.dy));
        Node { division, length, children, bounds }
    }
}

impl DividingLine {
    /// Tests which side of the line the given point is on: 0 (front/right) or 1
    /// (back/left) (`P_PointOnDivlineSide`).
    pub fn side(&self, point: Point) -> usize {
        if self.dx == 0.0 {
            return usize::from((point.x <= self.x) == (self.dy > 0.0));
        }
        if self.dy == 0.0 {
            return usize::from((point.y <= self.y) == (self.dx < 0.0));
        }
        let dx = point.x - self.x;
        let dy = point.y - self.y;

        // try to quickly decide by looking at sign bits
        if (self.dy < 0.0) ^ (self.dx < 0.0) ^ (dx < 0.0) ^ (dy < 0.0) {
            // left is negative
            return usize::from((self.dy < 0.0) ^ (dx < 0.0));
        }
        let left = dx * self.dy;
        let right = dy * self.dx;
        usize::from(right >= left)
    }
}
