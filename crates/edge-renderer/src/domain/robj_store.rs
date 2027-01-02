use std::collections::BTreeMap;

use edge_core::domain::{GameEvent, MobjEvent, MobjId, State};

use crate::domain::{Robj, RobjState};

/// The render objects of the level.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RobjStore {
    robjs: BTreeMap<MobjId, Robj>,
}

impl RobjStore {
    /// Follows a change in the simulation.  The events must arrive in their
    /// original order.  `states` are those of the definitions.
    pub fn apply(&mut self, event: &GameEvent, states: &[State]) {
        let GameEvent::Mobj { id, event } = event else { return };
        match event {
            MobjEvent::Created(appearance) => {
                self.robjs.insert(*id, Robj::new(appearance.clone()));
            }
            MobjEvent::Removed => {
                self.robjs.remove(id);
            }
            _ => {
                if let Some(robj) = self.robjs.get_mut(id) {
                    robj.apply(event, states);
                }
            }
        }
    }

    /// See [`Rworld::restore`](crate::domain::Rworld::restore).
    pub(crate) fn restore(&mut self, states: &BTreeMap<MobjId, RobjState>) {
        for (id, state) in states {
            if let Some(robj) = self.robjs.get_mut(id) {
                robj.restore(state);
            }
        }
    }

    pub fn get(&self, id: MobjId) -> Option<&Robj> {
        self.robjs.get(&id)
    }

    /// All render objects, in no special order.
    pub fn iter(&self) -> impl Iterator<Item = (MobjId, &Robj)> {
        self.robjs.iter().map(|(&id, robj)| (id, robj))
    }
}
