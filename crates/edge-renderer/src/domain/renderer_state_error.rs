use std::error::Error;
use std::fmt::{self, Display, Formatter};

use edge_core::domain::{LineId, MobjId, PlayerId};

/// A [`RendererState`](crate::domain::RendererState) does not belong to the loaded
/// level, or is damaged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RendererStateError {
    /// It contains an object which is not in the level.
    UnknownObject(MobjId),
    /// It does not contain this object of the level.
    MissingObject(MobjId),
    UnknownPlayer(PlayerId),
    UnknownLine(LineId),
    /// An object or weapon has a skin with this number.
    InvalidSkin(i32),
}

impl Display for RendererStateError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            RendererStateError::UnknownObject(MobjId { index, generation }) => {
                write!(f, "object {index}.{generation} is not in the level")
            }
            RendererStateError::MissingObject(MobjId { index, generation }) => {
                write!(f, "no display data for object {index}.{generation}")
            }
            RendererStateError::UnknownPlayer(PlayerId(id)) => {
                write!(f, "player {id} is not in the game")
            }
            RendererStateError::UnknownLine(LineId(id)) => {
                write!(f, "line {id} is not in the level")
            }
            RendererStateError::InvalidSkin(skin) => write!(f, "invalid skin number {skin}"),
        }
    }
}

impl Error for RendererStateError {}
