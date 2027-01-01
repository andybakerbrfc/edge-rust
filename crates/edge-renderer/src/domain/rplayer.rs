use std::collections::BTreeMap;

use edge_core::domain::{PlayerAppearance, PlayerEvent, State, StateId, WeaponLayer};

use crate::domain::model_change::{continues_model, model_progress};

/// What is needed to draw the view of a player.
#[derive(Clone, Debug, PartialEq)]
pub struct Rplayer {
    /// The values which the simulation has too.
    pub appearance: PlayerAppearance,
    /// The frame of a weapon model changes gradually, starting from that of this
    /// state.
    ///
    /// last frame for weapon models (`weapon_last_frame`)
    pub last_weapon_state: Option<StateId>,
    /// The skins of the weapon models, by slot (`playerweapon_t::model_skin`).
    pub weapon_skins: BTreeMap<usize, i32>,
}

impl Rplayer {
    pub fn new(appearance: PlayerAppearance) -> Rplayer {
        Rplayer { appearance, last_weapon_state: None, weapon_skins: BTreeMap::new() }
    }

    /// Follows a change in the simulation.  `states` are those of the definitions.
    pub fn apply(&mut self, event: &PlayerEvent, states: &[State]) {
        match *event {
            PlayerEvent::WeaponStateEntered { layer, state: Some(state), .. } => {
                // model interpolation stuff
                //
                // All layers share the last state, see number 23 in
                // `docs/observed-bugs.md`.
                let old = self.appearance.sprite(layer).state;
                self.last_weapon_state = old.filter(|&old| continues_model(states, old, state));
            }
            PlayerEvent::WeaponRaised(_) => self.last_weapon_state = None,
            PlayerEvent::WeaponSkinChanged { slot, skin } => {
                self.weapon_skins.insert(slot, skin);
            }
            _ => {}
        }
        self.appearance.apply(event);
    }

    /// The skin of the weapon in the hands.
    pub fn weapon_skin(&self) -> i32 {
        let slot = self.appearance.ready_weapon;
        slot.and_then(|slot| self.weapon_skins.get(&slot)).copied().unwrap_or(1)
    }

    /// How far the model of the weapon has changed from the frame of
    /// `last_weapon_state` to the current one, from 0 to 1 (part of
    /// `RGL_DrawWeaponModel`).
    pub fn weapon_progress(&self, states: &[State]) -> f32 {
        let weapon = self.appearance.sprite(WeaponLayer::Weapon);
        model_progress(states, self.last_weapon_state, weapon.state, weapon.tics)
    }
}
