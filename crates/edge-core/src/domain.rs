//! The definitions of the game.

mod animation;
mod definitions;
mod playlist_entry;
mod sound;
mod switch;

pub use animation::{Animation, AnimationKind};
pub use definitions::Definitions;
pub use playlist_entry::{MusicFormat, MusicSource, PlaylistEntry};
pub use sound::Sound;
pub use switch::Switch;
