use crate::domain::flag_set::flag_set;
use crate::domain::{Angle, Damage, ExitKind, MovingPlane, PlaneDefault, SectorLight, WhenAppear};

/// What a sector with this number does (`sectortype_c`).
///
/// The C++ version also has a field `crush`, which nothing uses.
#[derive(Clone, Debug, PartialEq)]
pub struct SectorType {
    pub number: i32,
    /// This sector gives you secret count
    pub secret: bool,
    /// Hub entry, player starts are treated differently
    pub hub: bool,
    // Gravity
    pub gravity: f32,
    pub friction: f32,
    pub viscosity: f32,
    pub drag: f32,
    // Movement
    pub floor: MovingPlane,
    pub ceiling: MovingPlane,
    /// Lighting
    pub light: SectorLight,
    /// Slime
    pub damage: Damage,
    /// -AJA- 1999/11/25: sector special flags
    pub special: SectorFlags,
    /// Exit.  Also disables god mode.
    pub exit: ExitKind,
    /// Colourmap changing
    /// -AJA- 1999/07/09: Now uses colmap.ddf
    pub colourmap: Option<String>,
    /// Ambient sound transfer
    pub ambient_sound: Option<String>,
    /// -AJA- 2008/01/20: Splash sounds
    pub splash_sound: Option<String>,
    /// -AJA- 1999/10/24: Appearance control.
    pub when_appear: WhenAppear,
    // -AJA- 2000/04/16: Pushing (fixed direction).
    pub push_speed: f32,
    pub push_z_speed: f32,
    pub push_angle: Angle,
}

flag_set! {
    /// `sector_flag_e`
    ///
    /// -AJA- 1999/11/25: Sector special flags
    SectorFlags {
        /// apply damage whenever in whole region (not just touching floor)
        WHOLE_REGION = 0x0001;
        /// goes with above: damage is proportional to how deep you're in
        /// Also affects pushing sectors.
        PROPORTIONAL = 0x0002;
        /// push _all_ things, including NOGRAVITY ones
        PUSH_ALL = 0x0008;
        /// the push force is constant, regardless of the mass
        PUSH_CONSTANT = 0x0010;
        /// breathing support: this sector contains no air.
        AIRLESS = 0x0020;
        /// player can swim in this sector
        SWIMMING = 0x0040;
    }
}

impl SectorType {
    /// `GRAVITY`
    pub const DEFAULT_GRAVITY: f32 = 8.0;
    /// `FRICTION`
    pub const DEFAULT_FRICTION: f32 = 0.9063;
    /// `VISCOSITY`
    pub const DEFAULT_VISCOSITY: f32 = 0.0;
    /// `DRAG`
    pub const DEFAULT_DRAG: f32 = 0.99;

    /// A sector type with the default values (`sectortype_c::Default`).
    pub fn new(number: i32) -> SectorType {
        SectorType {
            number,
            secret: false,
            hub: false,
            gravity: SectorType::DEFAULT_GRAVITY,
            friction: SectorType::DEFAULT_FRICTION,
            viscosity: SectorType::DEFAULT_VISCOSITY,
            drag: SectorType::DEFAULT_DRAG,
            floor: MovingPlane::new(PlaneDefault::FloorSector),
            ceiling: MovingPlane::new(PlaneDefault::CeilingSector),
            light: SectorLight::default(),
            damage: Damage::sector(),
            special: SectorFlags::NONE,
            exit: ExitKind::None,
            colourmap: None,
            ambient_sound: None,
            splash_sound: None,
            when_appear: WhenAppear::ALWAYS,
            push_speed: 0.0,
            push_z_speed: 0.0,
            push_angle: Angle::ZERO,
        }
    }
}
