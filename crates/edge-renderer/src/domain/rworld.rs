use std::ops::RangeInclusive;

use edge_core::domain::{GameEvent, ImageReference, State};

use crate::domain::{RendererState, RendererStateError, Rmap, RobjStore, RplayerStore};

/// The skins which a model can have.
const SKINS: RangeInclusive<i32> = 0..=9;

/// Everything that the renderer knows about the game.
#[derive(Clone, Debug, PartialEq)]
pub struct Rworld {
    pub map: Rmap,
    pub robjs: RobjStore,
    pub players: RplayerStore,
}

impl Rworld {
    /// Without a level.  `sky` is the image which is replaced by the sky.
    pub fn new(sky: ImageReference) -> Rworld {
        Rworld {
            map: Rmap::new(sky),
            robjs: RobjStore::default(),
            players: RplayerStore::default(),
        }
    }

    /// Follows a change in the simulation.  The events must arrive in their
    /// original order.  `states` are those of the definitions.
    pub fn apply(&mut self, event: &GameEvent, states: &[State]) {
        self.map.apply(event);
        self.robjs.apply(event, states);
        self.players.apply(event, states);
    }

    /// What a savegame needs of the renderer.
    pub fn state(&self) -> RendererState {
        RendererState {
            robjs: self.robjs.iter().map(|(id, robj)| (id, robj.state())).collect(),
            weapon_skins: self
                .players
                .iter()
                .map(|(id, player)| (id, player.weapon_skins.clone()))
                .collect(),
            seen_lines: self.map.seen_lines(),
        }
    }

    /// Goes back to the state of a savegame.  Comes after the events which describe
    /// the loaded level, because these create the objects, players and lines.
    ///
    /// The identifiers in the state must be those of the loaded level.  If one is not,
    /// nothing changes.  A player can be missing, because players do not come back when
    /// a level of a hub is visited again.  Their weapons keep their skins.
    pub fn restore(&mut self, state: &RendererState) -> Result<(), RendererStateError> {
        self.validate(state)?;
        self.robjs.restore(&state.robjs);
        self.players.restore(&state.weapon_skins);
        self.map.restore_seen_lines(&state.seen_lines);
        Ok(())
    }

    fn validate(&self, state: &RendererState) -> Result<(), RendererStateError> {
        if let Some(&id) = state.robjs.keys().find(|&&id| self.robjs.get(id).is_none()) {
            return Err(RendererStateError::UnknownObject(id));
        }
        if let Some((id, _)) = self.robjs.iter().find(|(id, _)| !state.robjs.contains_key(id)) {
            return Err(RendererStateError::MissingObject(id));
        }
        let mut players = state.weapon_skins.keys();
        if let Some(&id) = players.find(|&&id| self.players.get(id).is_none()) {
            return Err(RendererStateError::UnknownPlayer(id));
        }
        if let Some(&id) = state.seen_lines.iter().find(|id| id.0 >= self.map.lines().len()) {
            return Err(RendererStateError::UnknownLine(id));
        }
        let weapon_skins = state.weapon_skins.values().flat_map(|skins| skins.values());
        let mut skins = state.robjs.values().map(|robj| &robj.model_skin).chain(weapon_skins);
        match skins.find(|skin| !SKINS.contains(skin)) {
            Some(&skin) => Err(RendererStateError::InvalidSkin(skin)),
            None => Ok(()),
        }
    }
}
