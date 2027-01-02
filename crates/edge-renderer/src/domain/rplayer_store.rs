use std::collections::BTreeMap;

use edge_core::domain::{GameEvent, PlayerEvent, PlayerId, State};

use crate::domain::Rplayer;

/// The views of all players.  Usually only one is drawn, but the player can switch to
/// another one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RplayerStore {
    players: BTreeMap<PlayerId, Rplayer>,
}

impl RplayerStore {
    /// Follows a change in the simulation.  The events must arrive in their
    /// original order.  `states` are those of the definitions.
    pub fn apply(&mut self, event: &GameEvent, states: &[State]) {
        let GameEvent::Player { id, event } = event else { return };
        match event {
            PlayerEvent::Removed => {
                self.players.remove(id);
            }
            PlayerEvent::Joined(appearance) => {
                self.players.insert(*id, Rplayer::new((**appearance).clone()));
            }
            _ => {
                if let Some(player) = self.players.get_mut(id) {
                    player.apply(event, states);
                }
            }
        }
    }

    /// See [`Rworld::restore`](crate::domain::Rworld::restore).
    pub(crate) fn restore(&mut self, weapon_skins: &BTreeMap<PlayerId, BTreeMap<usize, i32>>) {
        for (id, skins) in weapon_skins {
            if let Some(player) = self.players.get_mut(id) {
                player.weapon_skins = skins.clone();
                player.last_weapon_state = None;
            }
        }
    }

    pub fn get(&self, id: PlayerId) -> Option<&Rplayer> {
        self.players.get(&id)
    }

    pub fn iter(&self) -> impl Iterator<Item = (PlayerId, &Rplayer)> {
        self.players.iter().map(|(&id, player)| (id, player))
    }
}
