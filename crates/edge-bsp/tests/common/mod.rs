//! Helpers for the tests of this crate.

use edge_bsp::domain::{
    Bounds, BspParts, DividingLine, LinePart, Node, NodeChild, Point, SegPart, VertexReference,
};
use edge_core::domain::{LineId, SectorId, SubsectorId};

/// Two rooms of 64 x 64 units next to each other, sector 0 on the left and sector 1 on
/// the right.  Line 0 is between them, and its front is on the right.
pub fn two_rooms() -> BspParts {
    let point = |x, y| Point::new(x, y);
    let wall = |start, end, sector| LinePart {
        ends: [start, end],
        two_sided: false,
        front: SectorId(sector),
        back: None,
    };
    let seg = |start, end, line, side, partner| SegPart {
        ends: [start, end].map(VertexReference::Map),
        wall: Some((LineId(line), side)),
        partner,
    };
    BspParts {
        vertices: vec![
            point(0.0, 0.0),
            point(0.0, 64.0),
            point(64.0, 64.0),
            point(64.0, 0.0),
            point(128.0, 64.0),
            point(128.0, 0.0),
        ],
        gl_vertices: Vec::new(),
        sector_count: 2,
        lines: vec![
            LinePart { ends: [3, 2], two_sided: true, front: SectorId(1), back: Some(SectorId(0)) },
            wall(3, 0, 0),
            wall(0, 1, 0),
            wall(1, 2, 0),
            wall(2, 4, 1),
            wall(4, 5, 1),
            wall(5, 3, 1),
        ],
        segs: vec![
            seg(2, 3, 0, 1, Some(4)),
            seg(3, 0, 1, 0, None),
            seg(0, 1, 2, 0, None),
            seg(1, 2, 3, 0, None),
            seg(3, 2, 0, 0, Some(0)),
            seg(2, 4, 4, 0, None),
            seg(4, 5, 5, 0, None),
            seg(5, 3, 6, 0, None),
        ],
        subsectors: vec![0..4, 4..8],
        nodes: vec![Node::new(
            DividingLine { x: 64.0, y: 0.0, dx: 0.0, dy: 64.0 },
            [1, 0].map(|i| NodeChild::Subsector(SubsectorId(i))),
            [Bounds::EMPTY; 2],
        )],
    }
}
