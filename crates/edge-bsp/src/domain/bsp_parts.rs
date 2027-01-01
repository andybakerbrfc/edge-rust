use std::ops::Range;

use edge_core::domain::{LineId, SectorId};

use crate::domain::{Node, Point};

/// The contents of the lumps of a level, as far as they describe its shape.  It does
/// not matter which version of GL nodes they had.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BspParts {
    /// `VERTEXES`
    pub vertices: Vec<Point>,
    /// `GL_VERT`: the points which the node builder has added.
    pub gl_vertices: Vec<Point>,
    /// The number of sectors in `SECTORS`.
    pub sector_count: usize,
    /// `LINEDEFS`, after the mistakes of the level were corrected.
    pub lines: Vec<LinePart>,
    /// `GL_SEGS`
    pub segs: Vec<SegPart>,
    /// `GL_SSECT`: the segs of each subsector.
    pub subsectors: Vec<Range<usize>>,
    /// `GL_NODES`.  Can be empty.
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LinePart {
    /// The positions of both ends in [`BspParts::vertices`].
    pub ends: [usize; 2],
    /// `MLF_TwoSided`, as it is in the level.
    pub two_sided: bool,
    /// The sector in front of the line.
    pub front: SectorId,
    /// The sector behind the line, also if it is not marked as two-sided.
    pub back: Option<SectorId>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SegPart {
    pub ends: [VertexReference; 2],
    /// The line and its side, 0 for front, 1 for back.  `None` for a miniseg.
    pub wall: Option<(LineId, usize)>,
    /// The position of the seg on the other side.
    pub partner: Option<usize>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VertexReference {
    /// A position in [`BspParts::vertices`].
    Map(usize),
    /// A position in [`BspParts::gl_vertices`].
    Gl(usize),
}
