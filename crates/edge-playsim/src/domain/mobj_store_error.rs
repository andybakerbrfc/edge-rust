use std::error::Error;
use std::fmt::{self, Display, Formatter};

use edge_core::domain::MobjId;

/// The objects of a savegame do not fit together.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MobjStoreError {
    /// The identifier is too large to come from a real game.
    InvalidId(MobjId),
    /// Two objects have the same place.
    DuplicateId(MobjId),
    /// The object was already removed when it was saved.
    Removed(MobjId),
    /// An object refers to another one which is not in the savegame.
    UnknownReference { object: MobjId, reference: MobjId },
}

impl Display for MobjStoreError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        let text = |id: &MobjId| format!("{}.{}", id.index, id.generation);
        match self {
            MobjStoreError::InvalidId(id) => write!(f, "invalid object number {}", text(id)),
            MobjStoreError::DuplicateId(id) => write!(f, "object {} exists twice", text(id)),
            MobjStoreError::Removed(id) => write!(f, "object {} was removed", text(id)),
            MobjStoreError::UnknownReference { object, reference } => {
                write!(f, "object {} refers to {}, which is missing", text(object), text(reference))
            }
        }
    }
}

impl Error for MobjStoreError {}
