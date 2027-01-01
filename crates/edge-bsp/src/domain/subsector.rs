use std::ops::Range;

use edge_core::domain::SectorId;

/// SubSector. (`subsector_t`)
///
/// References a Sector.
/// Basically, this is a list of LineSegs, indicating the visible walls
/// that define all sides of a convex BSP leaf.
#[derive(Clone, Debug, PartialEq)]
pub struct Subsector {
    pub sector: SectorId,
    /// The numbers of its segs, sorted in clockwise order.
    pub segs: Range<usize>,
    /// -AJA- 2004/04/20: used when emulating deep-water TRICK
    //
    // The sector around it, whose floor and ceiling are drawn instead.
    pub deep_water: Option<SectorId>,
}
