use edge_bsp::domain::Point;
use edge_core::domain::{Angle, MobjAppearance, MobjEvent, PlayerId, RenderFlags};

use crate::domain::AutomapColour;

/// What the automap needs to know of a map object (part of `mobj_t`).
#[derive(Clone, Debug, PartialEq)]
pub struct AutomapObject {
    pub position: Point,
    pub angle: Angle,
    pub radius: f32,
    pub flags: RenderFlags,
    pub player: Option<PlayerId>,
}

impl AutomapObject {
    pub fn new(appearance: &MobjAppearance) -> AutomapObject {
        AutomapObject {
            position: Point::new(appearance.position.x, appearance.position.y),
            angle: appearance.angle,
            radius: appearance.radius,
            flags: appearance.flags,
            player: appearance.player,
        }
    }

    /// Follows a change in the simulation.
    pub fn apply(&mut self, event: &MobjEvent) {
        match *event {
            MobjEvent::Moved { position, .. } => self.position = Point::new(position.x, position.y),
            MobjEvent::Turned { angle, .. } => self.angle = angle,
            MobjEvent::SizeChanged { radius, .. } => self.radius = radius,
            MobjEvent::FlagsChanged(flags) => self.flags = flags,
            MobjEvent::PlayerChanged(player) => self.player = player,
            _ => {}
        }
    }

    /// The colour of an object which is not a player (part of `AM_WalkThing`).
    pub fn colour(&self) -> AutomapColour {
        // -AJA- more colourful things
        if self.flags.contains(RenderFlags::SPECIAL) {
            AutomapColour::Item
        } else if self.flags.contains(RenderFlags::MISSILE) {
            AutomapColour::Missile
        } else if self.flags.contains(RenderFlags::MONSTER.and(RenderFlags::DEAD)) {
            AutomapColour::Corpse
        } else if self.flags.contains(RenderFlags::MONSTER) {
            AutomapColour::Monster
        } else {
            AutomapColour::Scenery
        }
    }
}
