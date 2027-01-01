use crate::domain::flag_set::flag_set;
use crate::domain::{Colour, Keys, MovingPlane, PlaneDefault, SectorLight, WhenAppear};

/// What a line with this number does (`linetype_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct LineType {
    pub number: i32,
    /// Linedef will change to this.
    pub new_trigger: i32,
    /// Determines whether line is shootable/walkable/pushable
    pub trigger: LineTrigger,
    /// Determines whether line is acted on by monsters/players/projectiles
    pub activators: Activators,
    /// Keys required to use
    pub keys: Keys,
    /// Number of times this line can be triggered. -1 = Any amount
    pub count: i32,
    pub floor: MovingPlane,
    pub ceiling: MovingPlane,
    pub donut: Donut,
    pub slider: SlidingDoor,
    /// Ladder -AJA- 2001/03/10
    ///
    /// height of ladder itself.  Zero or negative disables.  Bottom of
    /// ladder comes from Y_OFFSET on the linedef.
    pub ladder_height: f32,
    pub teleport: Teleport,
    /// LIGHT SPECIFIC
    /// Things may be added here; start strobing/flashing glowing lights.
    pub light: SectorLight,
    // EXIT SPECIFIC
    pub exit: ExitKind,
    pub hub_exit: i32,
    // SCROLLER SPECIFIC
    pub scroll_x_speed: f32,
    pub scroll_y_speed: f32,
    pub scroll_parts: WallParts,
    /// -ACB- 1998/09/11 Message handling
    pub failed_message: String,
    /// -AJA- 2011/01/14: sound for unusable locked door
    pub failed_sound: Option<String>,
    /// Colourmap changing
    /// -AJA- 1999/07/09: Now uses colmap.ddf
    pub colourmap: Option<String>,
    // Property Transfers (`None` if unset, `FLO_UNUSED` in C++)
    pub gravity: Option<f32>,
    pub friction: Option<f32>,
    pub viscosity: Option<f32>,
    pub drag: Option<f32>,
    /// Ambient sound transfer
    pub ambient_sound: Option<String>,
    /// Activation sound (overrides the switch sound)
    pub activate_sound: Option<String>,
    pub music: i32,
    /// Automatically trigger this line at level start ?
    pub automatic: bool,
    /// Activation only possible from right side of line
    pub single_sided: bool,
    /// -AJA- 1999/06/21: Extra floor handling
    pub extra_floor: ExtraFloor,
    /// -AJA- 1999/06/30: TRANSLUCENT MID-TEXTURES
    pub translucency: f32,
    /// -AJA- 1999/10/24: Appearance control.
    pub when_appear: WhenAppear,
    /// -AJA- 1999/12/07: line special flags
    pub special: LineFlags,
    /// -AJA- 2000/01/09: enable (if +1) or disable (if -1) all radius
    ///       triggers with the same tag as the linedef.
    pub trigger_effect: TriggerEffect,
    // -AJA- 2000/09/28: BOOM compatibility fields (and more !).
    pub line_effect: LineEffects,
    pub line_parts: WallParts,
    pub sector_effect: SectorEffects,
    pub portal_effect: PortalEffects,
    pub slope_type: SlopeKinds,
    /// -AJA- 2007/07/05: color for effects (e.g. MIRRORs)
    pub effect_colour: Option<Colour>,
}

/// Triggers (What the line triggers) (`trigger_e`)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LineTrigger {
    None,
    Shootable,
    Walkable,
    Pushable,
    /// same as pushable, but ignore any tag
    Manual,
}

/// `exittype_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExitKind {
    None,
    Normal,
    Secret,
    Hub,
}

/// What happens to scripts with the tag of the line (`trigger_effect`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TriggerEffect {
    None,
    Enable,
    Disable,
}

/// --> Donut definition class (`donutdef_c`)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Donut {
    /// Do Donut?
    ///
    /// FIXME! Make the objects that use this require
    ///        a pointer/ref. This becomes an
    ///        therefore becomes an unnecessary entry
    pub is_donut: bool,
    // SFX for inner donut parts
    pub in_sound: Option<String>,
    pub in_stop_sound: Option<String>,
    // SFX for outer donut parts
    pub out_sound: Option<String>,
    pub out_stop_sound: Option<String>,
}

/// --> Sliding Door Definition (`sliding_door_c`)
///
/// Thin Sliding Doors
/// -AJA- 2000/08/05: added this.
#[derive(Clone, Debug, PartialEq)]
pub struct SlidingDoor {
    /// type of slider, normally SLIDE_None
    pub kind: SlideKind,
    /// how fast it opens/closes
    pub speed: f32,
    /// time to wait before returning (in tics).  Note: door stays open
    /// after the last activation.
    pub pause_time: i32,
    /// whether or not the texture can be seen through
    pub see_through: bool,
    /// how far it actually opens (usually 100%)
    pub distance: f32,
    // sound effects.
    pub start_sound: Option<String>,
    pub open_sound: Option<String>,
    pub close_sound: Option<String>,
    pub stop_sound: Option<String>,
}

/// `slidetype_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SlideKind {
    /// not a slider
    None,
    /// door slides left (when looking at the right side)
    Left,
    /// door slides right (when looking at the right side)
    Right,
    /// door opens from middle
    Centre,
}

/// --> Teleport def class (`teleportdef_c`)
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Teleport {
    /// If true, teleport activator
    ///
    /// FIXME! Make the objects that use this require
    ///        a pointer/ref. This
    ///        therefore becomes an unnecessary entry
    pub is_teleport: bool,
    /// The name of the effect object spawned when going in...
    pub in_effect: String,
    /// The name of the effect object spawned when going out...
    pub out_effect: String,
    /// Teleport delay
    pub delay: i32,
    /// Special flags.
    pub special: TeleportFlags,
}

/// `extrafloordef_c`
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExtraFloor {
    pub kind: ExtraFloorKind,
    /// remove an extra floor (`EFCTL_Remove`)
    pub removes: bool,
}

flag_set! {
    /// Triggers (What object types can cause the line to be triggered)
    /// (`trigacttype_e`)
    Activators {
        PLAYER = 1;
        MONSTER = 2;
        OTHER = 4;
        /// -AJA- 2009/10/17
        NO_BOT = 8;
    }
}

flag_set! {
    /// -AJA- 1999/06/21: extra floor types (`extrafloor_type_e`)
    ExtraFloorKind {
        /// keeps the value from being zero
        PRESENT = 0x0001;
        /// floor is thick, has sides.  When clear: surface only
        THICK = 0x0002;
        /// floor is liquid, i.e. non-solid.  When clear: solid
        LIQUID = 0x0004;
        /// can monsters see through this extrafloor ?
        SEE_THROUGH = 0x0010;
        /// things with the WATERWALKER tag will not fall through.
        /// Also, certain player sounds (pain, death) can be overridden when
        /// in a water region.  Scope for other "waterish" effects...
        WATER = 0x0020;
        /// the region properties will "flood" all lower regions (unless it
        /// finds another flooder).
        FLOODER = 0x0040;
        /// the properties (lighting etc..) below are not transferred from
        /// the dummy sector, they'll be the same as the above region.
        NO_SHADE = 0x0080;
        /// take the side texture for THICK floors from the upper part of the
        /// sidedef where the thick floor is drawn (instead of tagging line).
        SIDE_UPPER = 0x0100;
        /// like above, but use the lower part.
        SIDE_LOWER = 0x0200;
        /// this controls the Y offsets on normal THICK floors.
        SIDE_MID_Y = 0x0800;
        /// Boom compatibility flag (for linetype 242)
        BOOM_TEXTURE = 0x1000;
    }
}

flag_set! {
    /// -AJA- 1999/07/12: teleporter special flags. (`teleportspecial_e`)
    TeleportFlags {
        /// keep same relative angle
        RELATIVE = 0x0001;
        /// keep same height off the floor
        SAME_HEIGHT = 0x0002;
        /// keep same momentum
        SAME_SPEED = 0x0004;
        /// keep same X/Y offset along line
        SAME_OFFSET = 0x0008;
        /// keep same _absolute_ angle (DEPRECATED)
        SAME_ABSOLUTE_DIRECTION = 0x0010;
        /// rotate by target angle     (DEPRECATED)
        ROTATE = 0x0020;
        /// target is a line (not a thing)
        LINE = 0x0100;
        /// pretend target was flipped 180 degrees
        FLIPPED = 0x0200;
        /// no fog or sound
        SILENT = 0x0400;
    }
}

flag_set! {
    /// `line_effect_type_e`
    LineEffects {
        /// make tagged lines (inclusive) 50% translucent
        TRANSLUCENCY = 1 << 0;
        /// make tagged walls (inclusive) scroll using vector
        VECTOR_SCROLL = 1 << 1;
        /// make source line scroll using sidedef offsets
        OFFSET_SCROLL = 1 << 2;
        // experimental: tagged walls (inclusive) scaling & skewing
        SCALE = 1 << 3;
        SKEW = 1 << 4;
        /// experimental: transfer properties to tagged walls (incl)
        LIGHT_WALL = 1 << 5;
        /// experimental: make tagged lines (exclusive) non-blocking
        UNBLOCK_THINGS = 1 << 6;
        /// experimental: make tagged lines (incl) block bullets/missiles
        BLOCK_SHOTS = 1 << 7;
        /// experimental: make tagged lines (incl) block monster sight
        BLOCK_SIGHT = 1 << 8;
    }
}

flag_set! {
    /// `sector_effect_type_e`
    SectorEffects {
        // transfer sector lighting to tagged floors/ceilings
        LIGHT_FLOOR = 0x0001;
        LIGHT_CEILING = 0x0002;
        // make tagged floors/ceilings scroll
        SCROLL_FLOOR = 0x0004;
        SCROLL_CEILING = 0x0008;
        /// push things on tagged floor
        PUSH_THINGS = 0x0010;
        // restore light/scroll/push in tagged floors/ceilings
        RESET_FLOOR = 0x0040;
        RESET_CEILING = 0x0080;
        // experimental: set floor/ceiling texture scale
        SCALE_FLOOR = 0x0100;
        SCALE_CEILING = 0x0200;
        // experimental: align floor/ceiling texture to line
        ALIGN_FLOOR = 0x0400;
        ALIGN_CEILING = 0x0800;
        // set various force parameters
        SET_FRICTION = 0x1000;
        WIND_FORCE = 0x2000;
        CURRENT_FORCE = 0x4000;
        POINT_FORCE = 0x8000;
    }
}

flag_set! {
    /// `portal_effect_type_e`
    PortalEffects {
        STANDARD = 1 << 0;
        MIRROR = 1 << 1;
        CAMERA = 1 << 2;
    }
}

flag_set! {
    /// -AJA- 2008/03/08: slope types (`slope_type_e`)
    SlopeKinds {
        DETAIL_FLOOR = 1 << 0;
        DETAIL_CEILING = 1 << 1;
    }
}

flag_set! {
    /// -AJA- 1999/10/12: Generalised scrolling parts of walls. (`scroll_part_e`)
    WallParts {
        RIGHT_UPPER = 0x0001;
        RIGHT_MIDDLE = 0x0002;
        RIGHT_LOWER = 0x0004;
        RIGHT = 0x0007;
        LEFT_UPPER = 0x0010;
        LEFT_MIDDLE = 0x0020;
        LEFT_LOWER = 0x0040;
        LEFT = 0x0070;
        LEFT_REVERSE_X = 0x0100;
        LEFT_REVERSE_Y = 0x0200;
    }
}

flag_set! {
    /// -AJA- 1999/12/07: Linedef special flags (`line_special_e`)
    LineFlags {
        /// player must be able to vertically reach this linedef to press it
        MUST_REACH = 1 << 0;
        /// don't change the texture on other linedefs with the same tag
        SWITCH_SEPARATE = 1 << 1;
        /// -AJA- 2007/09/14: for SECTOR_EFFECT with no tag
        BACK_SECTOR = 1 << 2;
    }
}

impl LineType {
    /// A line type with the default values (`linetype_c::Default`).
    pub fn new(number: i32) -> LineType {
        LineType {
            number,
            new_trigger: 0,
            trigger: LineTrigger::None,
            activators: Activators::NONE,
            keys: Keys::NONE,
            count: -1,
            floor: MovingPlane::new(PlaneDefault::FloorLine),
            ceiling: MovingPlane::new(PlaneDefault::CeilingLine),
            donut: Donut::default(),
            slider: SlidingDoor::default(),
            ladder_height: 0.0,
            teleport: Teleport::default(),
            light: SectorLight::default(),
            exit: ExitKind::None,
            hub_exit: 0,
            scroll_x_speed: 0.0,
            scroll_y_speed: 0.0,
            scroll_parts: WallParts::NONE,
            failed_message: String::new(),
            failed_sound: None,
            colourmap: None,
            gravity: None,
            friction: None,
            viscosity: None,
            drag: None,
            ambient_sound: None,
            activate_sound: None,
            music: 0,
            automatic: false,
            single_sided: false,
            extra_floor: ExtraFloor::default(),
            translucency: 1.0,
            when_appear: WhenAppear::ALWAYS,
            special: LineFlags::NONE,
            trigger_effect: TriggerEffect::None,
            line_effect: LineEffects::NONE,
            line_parts: WallParts::NONE,
            sector_effect: SectorEffects::NONE,
            portal_effect: PortalEffects::NONE,
            slope_type: SlopeKinds::NONE,
            effect_colour: Some(Colour::BLACK),
        }
    }
}

impl Default for SlidingDoor {
    fn default() -> SlidingDoor {
        SlidingDoor {
            kind: SlideKind::None,
            speed: 4.0,
            pause_time: 150,
            see_through: false,
            distance: 0.9,
            start_sound: None,
            open_sound: None,
            close_sound: None,
            stop_sound: None,
        }
    }
}
