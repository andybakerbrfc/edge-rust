use crate::domain::flag_set::flag_set;
use crate::domain::{AmmoKind, Angle, StateGroup, StateId};

/// A weapon of the player (`weapondef_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct Weapon {
    /// Weapon's name, etc...
    pub name: String,
    /// The first and the second attack.
    pub attacks: [WeaponAttack; 2],
    /// Amount of kick this weapon gives
    pub kick: f32,

    /// range of states used
    pub states: StateGroup,
    /// State to use when raising the weapon
    pub up_state: Option<StateId>,
    /// State to use when lowering the weapon (if changing weapon)
    pub down_state: Option<StateId>,
    /// State that the weapon is ready to fire in
    pub ready_state: Option<StateId>,
    /// State when weapon is empty.  Usually zero
    pub empty_state: Option<StateId>,
    /// State to use when polishing weapon
    pub idle_state: Option<StateId>,
    /// Crosshair states
    pub crosshair_state: Option<StateId>,
    /// State showing viewfinder when zoomed.  Can be zero
    pub zoom_state: Option<StateId>,

    /// Not given for cheats (Note: set by #CLEARALL)
    pub no_cheat: bool,
    /// The player gets this weapon on spawn.  (Fist + Pistol)
    pub auto_give: bool,
    /// This weapon gives feedback on hit (chainsaw)
    pub feedback: bool,
    /// This weapon upgrades a previous one.
    pub upgraded_weapon: Option<String>,
    /// This affects how it will be selected if out of ammo.  Also
    /// determines the cycling order when on the same key.  Dangerous
    /// weapons are not auto-selected when out of ammo.
    pub priority: i32,
    pub dangerous: bool,
    /// Attack type for the WEAPON_EJECT code pointer.
    pub eject_attack: Option<String>,

    // Sounds.
    /// Played at the start of every readystate
    pub idle_sound: Option<String>,
    /// Played while the trigger is held (chainsaw)
    pub engaged_sound: Option<String>,
    /// Played while the trigger is held and it is pointed at a target.
    pub hit_sound: Option<String>,
    /// Played when the weapon is selected
    pub start_sound: Option<String>,
    // Misc sounds
    pub sound1: Option<String>,
    pub sound2: Option<String>,
    pub sound3: Option<String>,

    /// This close combat weapon should not push the target away (chainsaw)
    pub no_thrust: bool,
    /// which number key this weapon is bound to, or -1 for none
    pub bind_key: i32,
    /// -AJA- 2000/03/18: when > 0, this weapon can zoom
    pub zoom_fov: Angle,
    /// -AJA- 2000/05/23: weapon loses accuracy when refired.
    pub refire_inaccurate: bool,
    /// -AJA- 2000/10/20: show current clip in status bar (not total)
    pub show_clip: bool,
    /// -AJA- 2007/11/12: clip is shared between 1st/2nd attacks.
    pub shared_clip: bool,
    // controls for weapon bob (up & down) and sway (left & right).
    // Given as percentages in DDF.
    pub bobbing: f32,
    pub swaying: f32,
    // -AJA- 2004/11/15: idle states (polish weapon, crack knuckles)
    pub idle_wait: i32,
    pub idle_chance: f32,
    /// -AJA- 2007/10/16: MD2 model support
    pub model_skin: i32,
    pub model_aspect: f32,
    pub model_bias: f32,
    pub model_forward: f32,
    pub model_side: f32,
}

/// What a weapon has twice, because it can have two attacks.
#[derive(Clone, Debug, PartialEq)]
pub struct WeaponAttack {
    /// Attack type used.
    pub attack: Option<String>,
    /// Type of ammo this weapon uses.  `None` if it needs none (`AM_NoAmmo`:
    /// Unlimited for chainsaw / fist).
    pub ammo: Option<AmmoKind>,
    /// Ammo used per shot.
    pub ammo_per_shot: i32,
    /// Amount of shots in a clip (if <= 1, non-clip weapon)
    pub clip_size: i32,
    /// If true, this is an automatic else it's semiauto
    pub automatic: bool,
    /// -AJA- 2000/01/12: weapon special flags
    pub special: WeaponFlags,
    /// State showing the weapon 'firing'
    pub attack_state: Option<StateId>,
    /// State showing the weapon being reloaded
    pub reload_state: Option<StateId>,
    /// State showing the weapon discarding a clip
    pub discard_state: Option<StateId>,
    /// State showing the weapon warming up
    pub warmup_state: Option<StateId>,
    /// State showing the muzzle flash
    pub flash_state: Option<StateId>,
}

flag_set! {
    /// `weapon_flag_e`
    ///
    /// -AJA- 2000/01/12: Weapon special flags
    WeaponFlags {
        /// monsters cannot hear this weapon
        SILENT_TO_MONSTERS = 0x0001;
        /// raise/lower states are animated
        ANIMATED = 0x0002;
        /// select new weapon when we run out of ammo
        SWITCH_AWAY = 0x0010;
        // reload flags:
        /// allow reload while holding trigger
        TRIGGER = 0x0100;
        /// automatically reload when new ammo is avail
        FRESH = 0x0200;
        /// enables the manual reload key
        MANUAL = 0x0400;
        /// manual reload: allow partial refill
        PARTIAL = 0x0800;
    }
}

impl WeaponAttack {
    fn new(special: WeaponFlags) -> WeaponAttack {
        WeaponAttack {
            attack: None,
            ammo: None,
            ammo_per_shot: 0,
            clip_size: 0,
            automatic: false,
            special,
            attack_state: None,
            reload_state: None,
            discard_state: None,
            warmup_state: None,
            flash_state: None,
        }
    }
}

impl Weapon {
    /// A weapon with the default values (`weapondef_c::Default`).
    pub fn new(name: String) -> Weapon {
        // `DEFAULT_WPSP`, without `SWITCH_AWAY`
        let second = WeaponFlags::TRIGGER.and(WeaponFlags::MANUAL).and(WeaponFlags::PARTIAL);
        let first = second.and(WeaponFlags::SWITCH_AWAY);
        Weapon {
            name,
            attacks: [WeaponAttack::new(first), WeaponAttack::new(second)],
            kick: 0.0,
            states: StateGroup::default(),
            up_state: None,
            down_state: None,
            ready_state: None,
            empty_state: None,
            idle_state: None,
            crosshair_state: None,
            zoom_state: None,
            no_cheat: false,
            auto_give: false,
            feedback: false,
            upgraded_weapon: None,
            priority: 0,
            dangerous: false,
            eject_attack: None,
            idle_sound: None,
            engaged_sound: None,
            hit_sound: None,
            start_sound: None,
            sound1: None,
            sound2: None,
            sound3: None,
            no_thrust: false,
            bind_key: -1,
            zoom_fov: Angle::ZERO,
            refire_inaccurate: false,
            show_clip: false,
            shared_clip: false,
            bobbing: 1.0,
            swaying: 1.0,
            idle_wait: 15 * 35,
            idle_chance: 0.12,
            model_skin: 1,
            model_aspect: 1.0,
            model_bias: 0.0,
            model_forward: 0.0,
            model_side: 0.0,
        }
    }
}
