use edge_core::domain::{
    Angle, ClassSet, MobjAppearance, MobjEvent, Position, RenderFlags, ThingTypeId,
};

/// What the status bar needs to know of a map object (part of `mobj_t`).  It shows
/// values of the player's own object and of the last attacker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HudObject {
    pub thing_type: ThingTypeId,
    pub position: Position,
    pub angle: Angle,
    /// looking up or down
    pub vertical_angle: Angle,
    /// The height of the floor below it.
    pub floor: f32,
    pub is_crouching: bool,
    /// sides in a fight
    pub side: ClassSet,
}

impl HudObject {
    pub fn new(appearance: &MobjAppearance) -> HudObject {
        HudObject {
            thing_type: appearance.thing_type,
            position: appearance.position,
            angle: appearance.angle,
            vertical_angle: appearance.vertical_angle,
            floor: appearance.floor,
            is_crouching: appearance.flags.contains(RenderFlags::CROUCHING),
            side: appearance.side,
        }
    }

    /// Follows a change in the simulation.
    pub fn apply(&mut self, event: &MobjEvent) {
        match *event {
            MobjEvent::Moved { position, .. } => self.position = position,
            MobjEvent::ZChanged(z) => self.position.z = z,
            MobjEvent::Turned { angle, vertical_angle } => {
                self.angle = angle;
                self.vertical_angle = vertical_angle;
            }
            MobjEvent::SpaceChanged { floor, .. } => self.floor = floor,
            MobjEvent::FlagsChanged(flags) => {
                self.is_crouching = flags.contains(RenderFlags::CROUCHING);
            }
            MobjEvent::TypeChanged(thing_type) => self.thing_type = thing_type,
            MobjEvent::SideChanged(side) => self.side = side,
            _ => {}
        }
    }
}
