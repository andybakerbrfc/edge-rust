use std::collections::{BTreeMap, BTreeSet};

use edge_core::domain::{LineId, MobjId, PlayerId};

use crate::domain::LightState;

/// What the renderer knows and nobody else does, for savegames.
///
/// None of it influences the simulation, so the simulation must never see it.  A
/// savegame contains it next to the state of the simulation.  Everything else in the
/// renderer comes back with the events after loading.
///
/// [`Rworld::state`](crate::domain::Rworld::state) reads it, and
/// [`Rworld::restore`](crate::domain::Rworld::restore) writes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RendererState {
    pub robjs: BTreeMap<MobjId, RobjState>,
    /// The skins of the weapon models of each player, by slot.
    pub weapon_skins: BTreeMap<PlayerId, BTreeMap<usize, i32>>,
    /// The lines which were drawn at least once (`MLF_Mapped`).
    pub seen_lines: BTreeSet<LineId>,
}

/// Part of `mobj_t`, as in `cpp/src/sv_mobj.cc`.
///
/// As in C++, smooth movements and gradual changes of models are not part of it.  They
/// are over after loading.
#[derive(Clone, Debug, PartialEq)]
pub struct RobjState {
    pub model_skin: i32,
    pub light: LightState,
}
