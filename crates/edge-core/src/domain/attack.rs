use crate::domain::flag_set::flag_set;
use crate::domain::{Angle, ClassSet, Damage, StateId, ThingType};

/// One way to attack, of monsters or weapons (`atkdef_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct Attack {
    pub name: String,
    pub style: AttackStyle,
    pub flags: AttackFlags,
    /// The names of sounds.
    pub attempt_sound: Option<String>,
    pub engaged_sound: Option<String>,
    pub accuracy_slope: f32,
    pub accuracy_angle: Angle,
    pub x_offset: f32,
    pub y_offset: f32,
    // -AJA- 1999/09/10.
    pub angle_offset: Angle,
    pub slope_offset: f32,
    /// -AJA- 2005/02/08.
    pub trace_angle: Angle,
    pub assault_speed: f32,
    pub height: f32,
    pub range: f32,
    pub count: i32,
    pub too_close: i32,
    /// -AJA- 2005/08/06.
    pub berserk_multiply: f32,
    pub damage: Damage,
    /// class of the attack.
    pub class: ClassSet,
    /// object init state: `LABEL` or `LABEL:NUMBER`.  Empty for the first one
    pub spawned_state: String,
    /// The state for `spawned_state`.  Only known after all definitions have been
    /// read (`DDF_AttackCleanUp`).
    pub initial_state: Option<StateId>,
    pub no_trace_chance: f32,
    pub keep_firing_chance: f32,
    /// the MOBJ that is integrated with this attack, or `None`
    ///
    /// -KM- 1999/01/29 Merged in thing commands, so there is one list of
    ///  thing commands for all types of things (scenery, items, creatures + projectiles)
    pub thing: Option<Box<ThingType>>,
    /// The name of the spawned object (for spawners).
    pub spawned_object: String,
    /// 0 for unlimited
    pub spawn_limit: i32,
    /// The name of the puff object.
    pub puff: String,
}

/// `attackstyle_e`
///
/// -KM- 1998/11/25 Added BFG SPRAY attack type.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttackStyle {
    None,
    Projectile,
    Spawner,
    TripleSpawner,
    Spreader,
    RandomSpread,
    Shot,
    Tracker,
    CloseCombat,
    ShootToSpot,
    SkullFly,
    SmartProjectile,
    Spray,
}

flag_set! {
    /// `attackflags_e`
    AttackFlags {
        TRACE_SMOKE = 1 << 0;
        KILL_FAILED_SPAWN = 1 << 1;
        PRESTEP_SPAWN = 1 << 2;
        SPAWN_TELEFRAGS = 1 << 3;
        NEED_SIGHT = 1 << 4;
        FACE_TARGET = 1 << 5;
        PLAYER = 1 << 6;
        FORCE_AIM = 1 << 7;
        ANGLED_SPAWN = 1 << 8;
        NO_TRIGGER_LINES = 1 << 9;
        SILENT_TO_MONSTERS = 1 << 10;
        NO_TARGET = 1 << 11;
        VAMPIRE = 1 << 12;
    }
}

impl Attack {
    /// An attack with the default values (`atkdef_c::Default`).
    pub fn new(name: String) -> Attack {
        Attack {
            name,
            style: AttackStyle::None,
            flags: AttackFlags::NONE,
            attempt_sound: None,
            engaged_sound: None,
            accuracy_slope: 0.0,
            accuracy_angle: Angle::ZERO,
            x_offset: 0.0,
            y_offset: 0.0,
            angle_offset: Angle::ZERO,
            slope_offset: 0.0,
            // 270 degrees / 16
            trace_angle: Angle(0xC000_0000 / 16),
            assault_speed: 0.0,
            height: 0.0,
            range: 0.0,
            count: 0,
            too_close: 0,
            berserk_multiply: 1.0,
            damage: Damage::new(),
            class: ClassSet::EMPTY,
            spawned_state: String::new(),
            initial_state: None,
            no_trace_chance: 0.0,
            keep_firing_chance: 0.0,
            thing: None,
            spawned_object: String::new(),
            spawn_limit: 0, // unlimited
            puff: String::new(),
        }
    }
}
