//! The definitions of the game.

mod animation;
mod definitions;
mod playlist_entry;
mod switch;

pub use animation::{Animation, AnimationKind};
pub use definitions::Definitions;
pub use playlist_entry::{MusicFormat, MusicSource, PlaylistEntry};
pub use switch::Switch;
