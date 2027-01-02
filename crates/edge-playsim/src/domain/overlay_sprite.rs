use edge_core::domain::StateId;

/// The part of a weapon sprite which only the simulation uses (part of `pspdef_t`).
///
/// The visible part is [`WeaponSprite`](edge_core::domain::WeaponSprite).
#[derive(Clone, Debug, PartialEq)]
pub struct OverlaySprite {
    /// state to enter next.
    pub next_state: Option<StateId>,
    // translucency values
    pub target_visibility: f32,
}

impl Default for OverlaySprite {
    fn default() -> OverlaySprite {
        OverlaySprite { next_state: None, target_visibility: 1.0 }
    }
}
