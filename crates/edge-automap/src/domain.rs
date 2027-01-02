//! The types of the automap.

mod automap_colour;
mod automap_level;
mod automap_object;
mod automap_options;
mod automap_view;

pub use automap_colour::{AutomapColour, AutomapColourStore};
pub use automap_level::AutomapLevel;
pub use automap_object::AutomapObject;
pub use automap_options::AutomapOptions;
pub use automap_view::AutomapView;
