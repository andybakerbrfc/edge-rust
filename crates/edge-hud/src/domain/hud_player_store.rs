use std::collections::BTreeMap;

use edge_core::domain::{GameEvent, MobjEvent, MobjId, PlayerEvent, PlayerId};

use crate::domain::{HudObject, HudPlayer};

/// All players.  A script can ask for each of them (`player.set_who`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudPlayerStore {
    players: BTreeMap<PlayerId, HudPlayer>,
    /// All map objects, because each of them can become an attacker.
    objects: BTreeMap<MobjId, HudObject>,
}

impl HudPlayerStore {
    /// Follows a change in the simulation.  The events must arrive in their
    /// original order.
    pub fn apply(&mut self, event: &GameEvent) {
        match event {
            GameEvent::Mobj { id, event } => self.apply_to_object(*id, event),
            GameEvent::Player { id, event } => self.apply_to_player(*id, event),
            _ => {}
        }
    }

    fn apply_to_object(&mut self, id: MobjId, event: &MobjEvent) {
        match event {
            MobjEvent::Created(appearance) => {
                self.objects.insert(id, HudObject::new(appearance));
            }
            MobjEvent::Removed => {
                self.objects.remove(&id);
            }
            _ => {
                if let Some(object) = self.objects.get_mut(&id) {
                    object.apply(event);
                }
            }
        }
        // After `Removed`, the players keep the last values.  The simulation says when it
        // forgets the object.
        let Some(&object) = self.objects.get(&id) else { return };
        for player in self.players.values_mut() {
            if player.appearance.mobj == Some(id) {
                player.body = Some(object);
            }
            if player.appearance.attacker == Some(id) {
                player.attacker = Some(object);
            }
        }
    }

    fn apply_to_player(&mut self, id: PlayerId, event: &PlayerEvent) {
        let object = |id: Option<MobjId>| self.objects.get(&id?).copied();
        match event {
            PlayerEvent::Joined(appearance) => {
                let appearance = (**appearance).clone();
                let body = object(appearance.mobj);
                let attacker = object(appearance.attacker);
                self.players.insert(id, HudPlayer { appearance, body, attacker });
            }
            PlayerEvent::Removed => {
                self.players.remove(&id);
            }
            _ => {
                let Some(player) = self.players.get_mut(&id) else { return };
                player.appearance.apply(event);
                match event {
                    PlayerEvent::MobjChanged(mobj) => player.body = object(*mobj),
                    PlayerEvent::AttackerChanged(attacker) => player.attacker = object(*attacker),
                    _ => {}
                }
            }
        }
    }

    pub fn get(&self, id: PlayerId) -> Option<&HudPlayer> {
        self.players.get(&id)
    }

    /// The number of players (`player.num_players`).
    pub fn count(&self) -> usize {
        self.players.len()
    }

    /// The player with this number in a script (`player.set_who`): 0 is the one at this
    /// computer, and the others follow the displayed one.  `None` if there are not that
    /// many.
    pub fn who(&self, index: usize, console: PlayerId, displayed: PlayerId) -> Option<PlayerId> {
        if index >= self.count() {
            return None;
        }
        if index == 0 {
            return Some(console);
        }
        // the players after the displayed one, then from the start again
        let after = self.players.range(displayed..).filter(|(id, _)| **id != displayed);
        let mut others = after.chain(&self.players).map(|(&id, _)| id);
        if index == 1 { Some(displayed) } else { others.nth(index - 2) }
    }
}
