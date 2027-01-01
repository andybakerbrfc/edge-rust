use edge_core::domain::{Position, SoundFlags, SoundId, SoundSource};

use crate::domain::SoundCategory;

/// A sound object: something that makes at least one sound, such as a map object
/// or a sector.
///
/// It is created by its first sound, and changed only by the events of the
/// simulation, see [`SobjStore::apply`](crate::domain::SobjStore::apply).
#[derive(Clone, Debug, PartialEq)]
pub struct Sobj {
    pub source: SoundSource,
    /// `None` for the user interface.
    pub position: Option<Position>,
    /// The oldest one first.
    pub sounds: Vec<SobjSound>,
}

/// A sound which was started.
#[derive(Clone, Debug, PartialEq)]
pub struct SobjSound {
    /// Chosen by the simulation.
    pub sound: SoundId,
    pub category: SoundCategory,
    pub flags: SoundFlags,
}
