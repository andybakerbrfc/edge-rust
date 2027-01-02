use crate::domain::{
    LineAppearance, LineEvent, LineId, MobjEvent, MobjId, PlayerEvent, PlayerId, SectorAppearance,
    SectorEvent, SectorId, SoundEvent,
};

/// Something that happened during a tic.
///
/// The simulation does not call the renderer, the sound code or the status bar.  It
/// returns these events in the order in which they happened, and they follow them.
#[derive(Clone, Debug, PartialEq)]
pub enum GameEvent {
    /// A level was loaded, and replaces the last one.  The positions in the lists are
    /// the numbers of the sectors and lines.
    ///
    /// Map objects are not part of it.  They have their own events.
    MapLoaded { sectors: Vec<SectorAppearance>, lines: Vec<LineAppearance> },
    /// A sector looks different.
    Sector { id: SectorId, event: SectorEvent },
    /// A line looks different.
    Line { id: LineId, event: LineEvent },
    /// A player has other values, or the weapon on the screen changes.
    Player { id: PlayerId, event: PlayerEvent },
    /// A map object looks different or is somewhere else.
    Mobj { id: MobjId, event: MobjEvent },
    /// A sound starts or stops.
    Sound(SoundEvent),
}
