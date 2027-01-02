//! Helpers for the tests of this crate.

use edge_core::domain::{
    Angle, ClassSet, MobjAppearance, MobjId, PlayerAppearance, Position, RenderFlags, SubsectorId,
    ThingTypeId,
};
use edge_hud::domain::{HudObject, HudPlayer};

pub const BODY: MobjId = MobjId { index: 0, generation: 0 };
pub const IMP: MobjId = MobjId { index: 1, generation: 0 };

/// A player who has nothing.
pub fn appearance() -> PlayerAppearance {
    let mut appearance = PlayerAppearance::new("Player1".to_owned(), false);
    appearance.mobj = Some(BODY);
    appearance.health = 100.0;
    appearance
}

/// An object which stands on the ground and looks to the east.
pub fn mobj(thing_type: usize, position: Position) -> MobjAppearance {
    MobjAppearance {
        thing_type: ThingTypeId(thing_type),
        position,
        subsector: SubsectorId(0),
        angle: Angle::ZERO,
        vertical_angle: Angle::ZERO,
        radius: 16.0,
        height: 56.0,
        floor: 0.0,
        ceiling: 128.0,
        state: None,
        tics: 0,
        flags: RenderFlags::NONE,
        visibility: 1.0,
        player: None,
        side: ClassSet::EMPTY,
    }
}

pub fn player(appearance: PlayerAppearance) -> HudPlayer {
    let body = Some(HudObject::new(&mobj(0, Position::default())));
    HudPlayer { appearance, body, attacker: None }
}
