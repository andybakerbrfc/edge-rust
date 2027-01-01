use edge_core::domain::GameEvent;

use crate::domain::{Line, SectorStore};

/// The parts of the level which can change.
///
/// The shape of the level, such as the points at the ends of each line, never changes.
/// It is in `Bsp` in `edge-bsp`, which the simulation shares with others.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Map {
    pub sectors: SectorStore,
    /// `lines` and `numlines`
    pub lines: Vec<Line>,
}

impl Map {
    /// Tells the renderer about the whole level.  This is the first event after
    /// loading it or a savegame.  Earlier events of the sectors and lines can be
    /// thrown away.
    pub fn loaded(&self) -> GameEvent {
        GameEvent::MapLoaded {
            sectors: self.sectors.iter().map(|sector| sector.appearance().clone()).collect(),
            lines: self.lines.iter().map(|line| line.appearance().clone()).collect(),
        }
    }
}
