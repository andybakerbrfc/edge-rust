use crate::domain::Angle;

/// --> Moving plane def (Ceilings, floors and doors) (`movplanedef_c`)
#[derive(Clone, Debug, PartialEq)]
pub struct MovingPlane {
    /// Type of floor: raise/lower/etc
    pub kind: MovementKind,
    /// True for a ceiling, false for a floor
    pub is_ceiling: bool,
    // How fast the plane moves.
    pub speed_up: f32,
    pub speed_down: f32,
    /// This refers to what the dest. height refers to.
    pub destination_reference: HeightReference,
    /// Destination height.
    pub destination: f32,
    // -AJA- 2001/05/28: This specifies the other height used.
    pub other_reference: HeightReference,
    pub other: f32,
    /// Floor texture to change to.
    pub texture: String,
    /// How much crush damage to do (0 for none).
    pub crush_damage: i32,
    /// PLAT/DOOR Specific: Time to wait before returning.
    pub pause_time: i32,
    /// The time before the plane starts to move.
    pub wait_time: i32,
    // Up/Down/Stop sfx
    pub start_sound: Option<String>,
    pub up_sound: Option<String>,
    pub down_sound: Option<String>,
    pub stop_sound: Option<String>,
    // Scrolling. -AJA- 2000/04/16
    pub scroll_angle: Angle,
    pub scroll_speed: f32,
    /// Boom compatibility bits
    pub ignore_texture: bool,
}

/// Movement type (`movetype_e`)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MovementKind {
    Undefined,
    Once,
    MoveWaitReturn,
    Continuous,
    Plat,
    Stairs,
    Stop,
    /// -AJA- 2004/10/07: added.
    Toggle,
    /// -AJA- 2006/11/17: added.
    Elevator,
}

/// Height Info Reference (`heightref_e`)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeightReference {
    pub base: HeightBase,
    // additive flags
    /// otherwise floor
    pub ceiling: bool,
    /// otherwise lowest
    pub highest: bool,
    /// otherwise absolute
    pub next: bool,
    /// otherwise excludes self
    pub include: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeightBase {
    /// Absolute from current position
    Absolute,
    /// Measure from current sector height
    Current,
    /// Measure from surrounding heights
    Surrounding,
    LowestLowerTexture,
    /// Use the triggering linedef
    Trigger,
}

/// Which default values a plane has (`movplanedef_c::default_e`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlaneDefault {
    CeilingLine,
    CeilingSector,
    DonutFloor,
    FloorLine,
    FloorSector,
}

impl HeightReference {
    pub const fn new(base: HeightBase) -> HeightReference {
        HeightReference { base, ceiling: false, highest: false, next: false, include: false }
    }
}

impl MovingPlane {
    /// `movplanedef_c::Default`
    pub fn new(default: PlaneDefault) -> MovingPlane {
        let speed = match default {
            PlaneDefault::CeilingLine | PlaneDefault::FloorLine => -1.0,
            PlaneDefault::DonutFloor => 0.5, // FLOORSPEED/2
            PlaneDefault::CeilingSector | PlaneDefault::FloorSector => 0.0,
        };
        // FIXME!!! Why are we using INT_MAX with a fp number?
        let height = if default == PlaneDefault::DonutFloor { i32::MAX as f32 } else { 0.0 };
        let other_reference = match default {
            PlaneDefault::CeilingLine => {
                HeightReference { ceiling: true, ..HeightReference::new(HeightBase::Current) }
            }
            PlaneDefault::FloorLine => HeightReference {
                highest: true,
                include: true,
                ..HeightReference::new(HeightBase::Surrounding)
            },
            _ => HeightReference::new(HeightBase::Absolute),
        };
        MovingPlane {
            kind: MovementKind::Undefined,
            is_ceiling: matches!(default, PlaneDefault::CeilingLine | PlaneDefault::CeilingSector),
            speed_up: speed,
            speed_down: speed,
            destination_reference: HeightReference::new(HeightBase::Absolute),
            destination: height,
            other_reference,
            other: height,
            texture: String::new(),
            crush_damage: 0,
            pause_time: 0,
            wait_time: 0,
            start_sound: None,
            up_sound: None,
            down_sound: None,
            stop_sound: None,
            scroll_angle: Angle::ZERO,
            scroll_speed: 0.0,
            ignore_texture: false,
        }
    }
}
