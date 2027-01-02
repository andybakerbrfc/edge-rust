use std::error::Error;
use std::fmt::{self, Display, Formatter};

/// The data of the level is damaged.  The numbers are positions in
/// [`BspParts`](crate::domain::BspParts).
///
/// In C++, some of these end the game with a message, and others read or write outside
/// of the arrays.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BspError {
    NoSegs,
    NoSubsectors,
    /// A line uses a vertex or sector which does not exist.
    InvalidLine(usize),
    /// A seg uses a vertex, line or partner which does not exist.
    InvalidSeg(usize),
    /// A seg belongs to a side which its line does not have.
    MissingSide(usize),
    /// No subsector contains this seg.
    UnusedSeg(usize),
    /// A subsector is empty, or uses segs which do not exist.
    InvalidSubsector(usize),
    /// A subsector has no walls, so its sector is not known.
    NoSector(usize),
    /// A node uses another one or a subsector which does not exist.
    InvalidNode(usize),
    /// A node contains itself.
    EndlessNode(usize),
}

impl Display for BspError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            BspError::NoSegs => write!(f, "level contains 0 gl-segs"),
            BspError::NoSubsectors => write!(f, "level contains 0 ssectors"),
            BspError::InvalidLine(i) => write!(f, "linedef #{i} has an invalid vertex or sector"),
            BspError::InvalidSeg(i) => write!(f, "seg #{i} has an invalid vertex, line or partner"),
            BspError::MissingSide(i) => write!(f, "missing side for seg #{i}"),
            BspError::UnusedSeg(i) => write!(f, "seg #{i} does not belong to a subsector"),
            BspError::InvalidSubsector(i) => write!(f, "subsector #{i} has invalid segs"),
            BspError::NoSector(i) => write!(f, "subsector #{i} has no walls"),
            BspError::InvalidNode(i) => write!(f, "node #{i} has an invalid child"),
            BspError::EndlessNode(i) => write!(f, "node #{i} contains itself"),
        }
    }
}

impl Error for BspError {}
