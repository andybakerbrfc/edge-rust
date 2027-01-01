use edge_core::domain::{LineId, SubsectorId};

use crate::domain::Point;

/// Where a sector is (part of `sector_t`).
#[derive(Clone, Debug, PartialEq)]
pub struct SectorShape {
    /// The lines on its border, in their original order.
    pub lines: Vec<LineId>,
    /// -AJA- 2000/03/30: Keep a list of child subsectors.
    //
    // The last one comes first, as in C++.
    pub subsectors: Vec<SubsectorId>,
    /// The middle of the box around its lines.  Its sounds come from here.
    pub middle: Point,
}
