use crate::domain::flag_set::flag_set;
use crate::domain::{
    Angle, Benefit, ClassSet, Colour, Damage, PickupEffect, SharedList, StateGroup, StateId,
};

const TICRATE: i32 = 35;

/// A kind of thing: monsters, items, decorations, players, projectiles
/// (`mobjtype_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct ThingType {
    // DDF Id
    pub name: String,
    /// The number in maps.  0 if it is not placed in maps, and
    /// [`ThingType::ATTACK_NUMBER`] if it belongs to an attack.
    pub number: i32,

    /// range of states used
    pub states: StateGroup,
    pub spawn_state: Option<StateId>,
    pub idle_state: Option<StateId>,
    pub chase_state: Option<StateId>,
    pub pain_state: Option<StateId>,
    pub missile_state: Option<StateId>,
    pub melee_state: Option<StateId>,
    pub death_state: Option<StateId>,
    pub overkill_state: Option<StateId>,
    pub raise_state: Option<StateId>,
    pub resurrect_state: Option<StateId>,
    pub meander_state: Option<StateId>,
    pub bounce_state: Option<StateId>,
    pub touch_state: Option<StateId>,
    pub gib_state: Option<StateId>,
    pub reload_state: Option<StateId>,

    pub reaction_time: i32,
    pub pain_chance: f32,
    pub spawn_health: f32,
    pub speed: f32,
    pub float_speed: f32,
    pub radius: f32,
    pub height: f32,
    pub step_size: f32,
    pub mass: f32,

    pub flags: ThingFlags,
    pub extended_flags: ExtendedFlags,
    pub hyper_flags: HyperFlags,

    pub explode_damage: Damage,
    /// normally zero (radius == damage)
    pub explode_radius: f32,

    // C++ has linked lists for these:
    /// linked list of losing benefits, or NULL
    pub lose_benefits: SharedList<Benefit>,
    /// linked list of pickup benefits, or NULL
    pub pickup_benefits: SharedList<Benefit>,
    /// linked list of pickup effects, or NULL
    pub pickup_effects: SharedList<PickupEffect>,
    /// pickup message, a reference to languages.ldf
    pub pickup_message: Option<String>,
    /// linked list of initial benefits for players, or NULL if none
    pub initial_benefits: SharedList<Benefit>,

    pub cast_order: i32,
    pub cast_title: String,
    pub respawn_time: i32,
    pub translucency: f32,
    pub min_attack_chance: f32,
    /// The name of a colourmap.
    pub palette_remap: Option<String>,

    pub jump_delay: i32,
    pub jump_height: f32,
    pub crouch_height: f32,
    pub view_height: f32,
    pub shot_height: f32,
    pub max_fall: f32,
    pub fast: f32,
    pub scale: f32,
    pub aspect: f32,
    pub bounce_speed: f32,
    pub bounce_up: f32,
    pub sight_slope: f32,
    pub sight_angle: Angle,
    pub ride_friction: f32,
    pub shadow_translucency: f32,

    // The names of sounds.
    pub see_sound: Option<String>,
    pub attack_sound: Option<String>,
    pub pain_sound: Option<String>,
    pub death_sound: Option<String>,
    pub overkill_sound: Option<String>,
    pub active_sound: Option<String>,
    pub walk_sound: Option<String>,
    pub jump_sound: Option<String>,
    pub no_way_sound: Option<String>,
    pub oof_sound: Option<String>,
    pub gasp_sound: Option<String>,

    pub fuse: i32,
    pub reload_shots: i32,

    /// armour control: armour_protect is how much damage the armour
    /// saves when the bullet/fireball hits you (1% to 100%).  Zero
    /// disables the association (between color and mobjtype_c).
    /// The 'erosion' is how much of the saved damage eats up the
    /// armour held: 100% is normal, at 0% you never lose it.
    pub armour_protect: f32,
    pub armour_deplete: f32,
    pub armour_class: ClassSet,

    pub side: ClassSet,
    pub player_number: i32,
    /// -AJA- 2007/08/08: sprite Y alignment in bbox
    pub y_alignment: SpriteAlignment,

    /// -AJA- 2007/10/16: MD2 model support
    pub model_skin: i32,
    pub model_scale: f32,
    pub model_aspect: f32,
    pub model_bias: f32,

    // breathing support: lung_capacity is how many tics we can last
    // underwater.  gasp_start is how long underwater before we gasp
    // when leaving it.  Damage and choking interval is in choke_damage.
    pub lung_capacity: i32,
    pub gasp_start: i32,
    pub choke_damage: Damage,

    /// controls how much the player bobs when walking.
    pub bobbing: f32,

    // what attack classes we are immune/resistant to (usually none).
    pub immunity: ClassSet,
    pub resistance: ClassSet,
    /// pass through us
    pub ghost: ClassSet,

    pub resist_multiply: f32,
    pub resist_pain_chance: f32,

    // The names of attacks.
    pub close_attack: Option<String>,
    pub range_attack: Option<String>,
    pub spare_attack: Option<String>,

    pub lights: [DynamicLight; 2],
    pub glow: GlowKind,

    /// -AJA- 2007/08/21: weakness support (head-shots etc)
    pub weakness: Weakness,

    // The names of other things.  They are empty if the definition does not
    // contain them.
    /// item to drop
    pub drop_item: String,
    /// blood object
    pub blood: String,
    /// respawn effect object
    pub respawn_effect: String,
    /// spot type for the `SHOOT_TO_SPOT' attack
    pub spit_spot: String,
}

/// dynamic light info (`dlight_info_c`)
#[derive(Clone, Debug, PartialEq)]
pub struct DynamicLight {
    pub kind: DynamicLightKind,
    /// IMAGES.DDF reference
    pub shape: String,
    pub radius: f32,
    pub colour: Option<Colour>,
    pub height: f32,
    pub leaky: bool,
}

/// `dlight_type_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DynamicLightKind {
    /// dynamic lighting disabled
    None,
    /// light texture is modulated with wall texture
    Modulate,
    /// light texture is simply added to wall
    Add,
    // backwards compatibility cruft
    //
    // `convert_old_lights` replaces them.
    CompatLinear,
    CompatQuadratic,
}

/// `glow_sector_type_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GlowKind {
    None,
    Floor,
    Ceiling,
    Wall,
}

/// `sprite_y_alignment_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpriteAlignment {
    BottomUp,
    Middle,
    TopDown,
}

/// The part of a thing where attacks hurt more (`weakness_info_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct Weakness {
    /// From the lowest to the highest, as fractions of the height of the thing.
    pub height: [f32; 2],
    pub angle: [Angle; 2],
    pub classes: ClassSet,
    pub multiply: f32,
    pub pain_chance: f32,
}

flag_set! {
    /// Misc. mobj flags (`mobjflag_t`)
    ThingFlags {
        /// Call P_TouchSpecialThing when touched.
        SPECIAL = 1 << 0;

        /// Blocks.
        SOLID = 1 << 1;

        /// Can be hit.
        SHOOTABLE = 1 << 2;

        /// Don't use the sector links (invisible but touchable).
        NO_SECTOR = 1 << 3;

        /// Don't use the blocklinks (inert but displayable)
        NO_BLOCKMAP = 1 << 4;

        /// Not to be activated by sound, deaf monster.
        AMBUSH = 1 << 5;

        /// Will try to attack right back.
        JUST_HIT = 1 << 6;

        /// Will take at least one step before attacking.
        JUST_ATTACKED = 1 << 7;

        /// On level spawning (initial position),
        /// hang from ceiling instead of stand on floor.
        SPAWN_CEILING = 1 << 8;

        /// Don't apply gravity (every tic), that is, object will float,
        /// keeping current height or changing it actively.
        NO_GRAVITY = 1 << 9;

        /// Movement flags. This allows jumps from high places.
        DROP_OFF = 1 << 10;

        /// For players, will pick up items.
        PICKUP = 1 << 11;

        /// Object is not checked when moving, no clipping is used.
        NO_CLIP = 1 << 12;

        /// Player: keep info about sliding along walls.
        SLIDE = 1 << 13;

        /// Allow moves to any height, no gravity.
        /// For active floaters, e.g. cacodemons, pain elementals.
        FLOAT = 1 << 14;

        /// Instantly cross lines, whatever the height differences may be
        /// (e.g. go from the bottom of a cliff to the top).
        /// Note: nothing to do with teleporters.
        TELEPORT = 1 << 15;

        /// Don't hit same species, explode on block.
        /// Player missiles as well as fireballs of various kinds.
        MISSILE = 1 << 16;

        /// Dropped by a demon, not level spawned.
        /// E.g. ammo clips dropped by dying former humans.
        DROPPED = 1 << 17;

        /// Use fuzzy draw (shadow demons or spectres),
        /// temporary player invisibility powerup.
        FUZZY = 1 << 18;

        /// Flag: don't bleed when shot (use puff),
        /// barrels and shootable furniture shall not bleed.
        NO_BLOOD = 1 << 19;

        /// Don't stop moving halfway off a step,
        /// that is, have dead bodies slide down all the way.
        CORPSE = 1 << 20;

        /// Floating to a height for a move, ???
        /// don't auto float to target's height.
        IN_FLOAT = 1 << 21;

        /// On kill, count this enemy object
        /// towards intermission kill total.
        /// Happy gathering.
        COUNT_KILL = 1 << 22;

        /// On picking up, count this item object
        /// towards intermission item total.
        COUNT_ITEM = 1 << 23;

        /// Special handling: skull in flight.
        /// Neither a cacodemon nor a missile.
        SKULL_FLY = 1 << 24;

        /// Don't spawn this object
        /// in death match mode (e.g. key cards).
        NOT_DEATHMATCH = 1 << 25;

        /// Monster grows (in)visible at certain times.
        STEALTH = 1 << 26;

        // NO LONGER USED (1 << 27), // was: JUSTPICKEDUP

        /// Object reacts to being touched (often violently :->)
        TOUCHY = 1 << 28;
    }
}

flag_set! {
    /// `mobjextendedflag_t`
    ExtendedFlags {
        /// -AJA- 2004/07/22: ignore certain types of damage
        /// (previously was the EF_BOSSMAN flag).
        EXPLODE_IMMUNE = 1 << 0;

        /// Used when varying visibility levels
        LESS_VISIBLE = 1 << 1;

        /// This thing does not respawn
        NO_RESPAWN = 1 << 2;

        /// double the chance of object using range attack
        NO_GRAVITY_KILL = 1 << 3;

        /// This thing is not loyal to its own type, fights its own
        DISLOYAL_TYPE = 1 << 4;

        /// This thing can be hurt by another thing with same attack
        OWN_ATTACK_HURTS = 1 << 5;

        /// Used for tracing (homing) projectiles, its the first time
        /// this projectile has been checked for tracing if set.
        FIRST_CHECK = 1 << 6;

        // NO LONGER USED (1 << 7),  // was: NOTRACE

        /// double the chance of object using range attack
        TRIGGER_HAPPY = 1 << 8;

        /// not targeted by other monsters for damaging them
        NEVER_TARGET = 1 << 9;

        /// Normally most monsters will follow a target which caused them
        /// damage for a length of time, even if another object inflicted
        /// pain upon them; with this enabled, they will not hold the grudge
        /// and switch targets to the other object that has caused them the
        /// more recent pain.
        NO_GRUDGE = 1 << 10;

        // NO LONGER USED (1 << 11),  // was: DUMMYMOBJ

        /// Archvile cannot resurrect this monster
        NO_RESURRECT = 1 << 12;

        /// Object bounces
        BOUNCE = 1 << 13;

        /// Thing walks along the edge near large dropoffs.
        EDGE_WALKER = 1 << 14;

        /// Monster falls with gravity when walks over cliff.
        GRAVITY_FALL = 1 << 15;

        /// Thing can be climbed on-top-of or over.
        CLIMBABLE = 1 << 16;

        /// Thing won't penetrate WATER extra floors.
        WATER_WALKER = 1 << 17;

        /// Thing is a monster.
        MONSTER = 1 << 18;

        /// Thing can cross blocking lines.
        CROSS_LINES = 1 << 19;

        /// Thing is never affected by friction
        NO_FRICTION = 1 << 20;

        /// Thing is optional, won't exist when -noextra is used.
        EXTRA = 1 << 21;

        /// Just bounced, won't enter bounce states until BOUNCE_REARM.
        JUST_BOUNCED = 1 << 22;

        /// Thing can be "used" (like linedefs) with the spacebar.  Thing
        /// will then enter its TOUCH_STATES (when they exist).
        USABLE = 1 << 23;

        /// Thing will block bullets and missiles.  -AJA- 2000/09/29
        BLOCK_SHOTS = 1 << 24;

        /// Player is currently crouching.  -AJA- 2000/10/19
        CROUCHING = 1 << 25;

        /// Missile can tunnel through enemies.  -AJA- 2000/10/23
        TUNNEL = 1 << 26;

        // NO LONGER USED (1 << 27),  // was: DLIGHT

        /// Thing has been gibbed.
        GIBBED = 1 << 28;

        /// -AJA- 2004/07/22: play the monster sounds at full volume
        /// (separated out from the BOSSMAN flag).
        ALWAYS_LOUD = 1 << 29;

        /// `EF_SIMPLEARMOUR`.  Armour is no monster, so the flag is free.
        SIMPLE_ARMOUR = 1 << 8;
    }
}

flag_set! {
    /// `mobjhyperflag_t`
    HyperFlags {
        /// -AJA- 2004/08/25: always pick up this item
        FORCE_PICKUP = 1 << 0;

        /// -AJA- 2004/09/02: immune from friendly fire
        SIDE_IMMUNE = 1 << 1;

        /// -AJA- 2005/05/15: friendly fire passes through you
        SIDE_GHOST = 1 << 2;

        /// -AJA- 2004/09/02: don't retaliate if hurt by friendly fire
        ULTRA_LOYAL = 1 << 3;

        /// -AJA- 2005/05/14: don't update the Z buffer (particles).
        NO_Z_BUFFER = 1 << 4;

        /// -AJA- 2005/05/15: the sprite hovers up and down
        HOVER = 1 << 5;

        /// -AJA- 2006/08/17: object can be pushed (wind/current/point)
        PUSHABLE = 1 << 6;

        /// -AJA- 2006/08/17: used by MT_PUSH and MT_PULL objects
        POINT_FORCE = 1 << 7;

        /// -AJA- 2006/10/19: scenery items don't block missiles
        PASS_MISSILE = 1 << 8;

        /// -AJA- 2007/11/03: invulnerable flag
        INVULNERABLE = 1 << 9;

        /// -AJA- 2007/11/06: gain health when causing damage
        VAMPIRE = 1 << 10;

        /// -AJA- 2008/01/11: compatibility for quadratic dlights
        QUADRATIC_COMPAT = 1 << 11;

        /// -AJA- 2009/10/15: HUB system: remember old avatars
        OLD_AVATAR = 1 << 12;

        /// -AJA- 2009/10/22: never autoaim at this monster/thing
        NO_AUTO_AIM = 1 << 13;

        /// -AJA- 2010/06/13: used for RTS command of same name
        WAIT_UNTIL_DEAD = 1 << 14;

        /// -AJA- 2010/12/23: force models to tilt by viewangle
        TILT = 1 << 15;
    }
}

impl Default for DynamicLight {
    fn default() -> DynamicLight {
        DynamicLight {
            kind: DynamicLightKind::None,
            shape: "DLIGHT_EXP".to_owned(),
            radius: 32.0,
            colour: Some(Colour::WHITE),
            height: 0.5,
            leaky: false,
        }
    }
}

impl Default for Weakness {
    fn default() -> Weakness {
        Weakness {
            height: [0.0, 1.0],
            angle: [Angle::ZERO, Angle::MAX],
            classes: ClassSet::EMPTY,
            multiply: 2.5,
            pain_chance: -1.0, // disabled
        }
    }
}

impl ThingType {
    /// special 'number' value which signifies that the mobjtype_c
    /// forms part of an ATTACKS.DDF entry.
    pub const ATTACK_NUMBER: i32 = -7777;

    /// `RIDE_FRICTION`
    pub const DEFAULT_RIDE_FRICTION: f32 = 0.7;

    /// A thing with the default values (`mobjtype_c::Default`).
    pub fn new(name: String, number: i32) -> ThingType {
        ThingType {
            name,
            number,
            states: StateGroup::default(),
            spawn_state: None,
            idle_state: None,
            chase_state: None,
            pain_state: None,
            missile_state: None,
            melee_state: None,
            death_state: None,
            overkill_state: None,
            raise_state: None,
            resurrect_state: None,
            meander_state: None,
            bounce_state: None,
            touch_state: None,
            gib_state: None,
            reload_state: None,
            reaction_time: 0,
            pain_chance: 0.0,
            spawn_health: 1000.0,
            speed: 0.0,
            float_speed: 2.0,
            radius: 0.0,
            height: 0.0,
            step_size: 24.0,
            mass: 100.0,
            flags: ThingFlags::NONE,
            extended_flags: ExtendedFlags::NONE,
            hyper_flags: HyperFlags::NONE,
            explode_damage: Damage::new(),
            explode_radius: 0.0,
            lose_benefits: SharedList::default(),
            pickup_benefits: SharedList::default(),
            pickup_effects: SharedList::default(),
            pickup_message: None,
            initial_benefits: SharedList::default(),
            cast_order: 0,
            cast_title: String::new(),
            respawn_time: 30 * TICRATE,
            translucency: 1.0,
            min_attack_chance: 0.0,
            palette_remap: None,
            jump_delay: TICRATE,
            jump_height: 0.0,
            crouch_height: 0.0,
            view_height: 0.75,
            shot_height: 0.64,
            max_fall: 0.0,
            fast: 1.0,
            scale: 1.0,
            aspect: 1.0,
            bounce_speed: 0.5,
            bounce_up: 0.5,
            sight_slope: 16.0,
            sight_angle: Angle::QUARTER,
            ride_friction: ThingType::DEFAULT_RIDE_FRICTION,
            shadow_translucency: 0.5,
            see_sound: None,
            attack_sound: None,
            pain_sound: None,
            death_sound: None,
            overkill_sound: None,
            active_sound: None,
            walk_sound: None,
            jump_sound: None,
            no_way_sound: None,
            oof_sound: None,
            gasp_sound: None,
            fuse: 0,
            reload_shots: 5,
            armour_protect: -1.0, // disabled!
            armour_deplete: 1.0,
            armour_class: ClassSet::FULL,
            side: ClassSet::EMPTY,
            player_number: 0,
            y_alignment: SpriteAlignment::BottomUp,
            model_skin: 1,
            model_scale: 1.0,
            model_aspect: 1.0,
            model_bias: 0.0,
            lung_capacity: 20 * TICRATE,
            gasp_start: 2 * TICRATE,
            choke_damage: Damage::choking(),
            bobbing: 1.0,
            immunity: ClassSet::EMPTY,
            resistance: ClassSet::EMPTY,
            ghost: ClassSet::EMPTY,
            resist_multiply: 0.4,
            resist_pain_chance: -1.0, // disabled
            close_attack: None,
            range_attack: None,
            spare_attack: None,
            lights: [DynamicLight::default(), DynamicLight::default()],
            glow: GlowKind::None,
            weakness: Weakness::default(),
            drop_item: String::new(),
            blood: String::new(),
            respawn_effect: String::new(),
            spit_spot: String::new(),
        }
    }

    /// Copies everything except the name and the number (`mobjtype_c::CopyDetail`).
    pub fn copy_from(&mut self, other: &ThingType) {
        let name = std::mem::take(&mut self.name);
        *self = ThingType { name, number: self.number, ..other.clone() };
    }

    /// Replaces the old types of dynamic lights
    /// (`mobjtype_c::DLightCompatibility`).
    pub fn convert_old_lights(&mut self) {
        for light in &mut self.lights {
            match light.kind {
                DynamicLightKind::CompatQuadratic => {
                    light.radius = 10.0 * light.radius.sqrt(); // `DLIT_COMPAT_RAD`
                    self.hyper_flags.set(HyperFlags::QUADRATIC_COMPAT, true);
                }
                DynamicLightKind::CompatLinear => {
                    light.radius = (f64::from(light.radius) * 1.3) as f32;
                }
                // nothing to do
                _ => continue,
            }
            light.kind = DynamicLightKind::Modulate;
            // dim the colour
            let dim = |part: u8| (f32::from(part) * 0.8) as u8; // `DLIT_COMPAT_ITY`
            // `NONE` is the colour 01FEFE in C++, and becomes a visible one here.
            let colour = light.colour.unwrap_or(Colour { red: 1, green: 254, blue: 254 });
            light.colour = Some(Colour {
                red: dim(colour.red),
                green: dim(colour.green),
                blue: dim(colour.blue),
            });
        }
        // ??	if (dlight[DL].radius > 500)
        // ??		dlight[DL].radius = 500;
    }
}
