use edge_core::domain::{Angle, LineId, SectorId, SubsectorId};

use crate::domain::Point;

/// The number of a seg (`seg_t *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SegId(pub usize);

/// The LineSeg (`seg_t`)
///
/// Defines part of a wall that faces inwards on a convex BSP leaf.
#[derive(Clone, Debug, PartialEq)]
pub struct Seg {
    pub start: Point,
    pub end: Point,
    pub angle: Angle,
    pub length: f32,
    /// -AJA- 1999/12/20: Reference to partner seg, or NULL if the seg
    ///       lies along a one-sided line.
    pub partner: Option<SegId>,
    /// -AJA- 1999/09/23: Reference to subsector on each side of seg,
    ///       back_sub is NULL for one-sided segs.
    ///       (Addendum: back_sub is obsolete with new `partner' field)
    pub front: SubsectorId,
    pub back: Option<SubsectorId>,
    // Sector references.
    // backsector is NULL for one sided lines
    pub front_sector: SectorId,
    pub back_sector: Option<SectorId>,
    /// -AJA- 1999/09/23: For "True BSP rendering", we keep track of the
    ///       `minisegs' which define all the non-wall borders of the
    ///       subsector.  Thus all the segs (normal + mini) define a
    ///       closed convex polygon.  When the `miniseg' field is true,
    ///       all the fields below it are unused.
    //
    // In Rust, a miniseg has no wall.
    pub wall: Option<SegWall>,
}

/// The part of a line which a seg covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegWall {
    pub line: LineId,
    /// 0 for front, 1 for back
    pub side: usize,
    /// The distance from the start of this side.
    pub offset: f32,
}
