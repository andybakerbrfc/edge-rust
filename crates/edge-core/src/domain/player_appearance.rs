use crate::domain::flag_set::flag_set;
use crate::domain::surface::replace;
use crate::domain::{
    AmmoKind, ArmourKind, Keys, MobjId, PlayerEvent, Powerup, StateId, WeaponId, WeaponLayer,
};

/// maximum weapons player can hold at once (`MAXWEAPONS`)
const MAX_WEAPONS: usize = 64;

/// Everything that the simulation and others know about a player (part of `player_t`).
///
/// The renderer, the automap and the status bar each need a part of it.  The position
/// and so on are those of the map object.  Gun flashes, kicks and the effects of powerups
/// are also events of the map object, such as
/// [`MobjEvent::ViewKicked`](crate::domain::MobjEvent).
#[derive(Clone, Debug, PartialEq)]
pub struct PlayerAppearance {
    /// player's name
    pub name: String,
    /// `PFL_Bot`.  It never changes.
    pub is_bot: bool,
    /// map object that this player controls.  Will be `None` outside of a
    /// level (e.g. on the intermission screen).
    pub mobj: Option<MobjId>,
    /// a measure of how fast we are actually moving, based on how far
    /// the player thing moves on the 2D map.
    pub actual_speed: f32,
    /// Determine POV, including viewpoint bobbing during movement.
    /// Focal origin above r.z
    /// will be `None` until the first think.
    pub eye_height: Option<f32>,
    /// when > 0, the player has activated zoom
    ///
    /// See number 26 in `docs/observed-bugs.md` for its unit.
    pub zoom_fov: i32,
    /// This is only used between levels,
    /// mo->health is used during levels.
    ///
    /// (This is not true for EDGE: the status bar always uses this one.)
    pub health: f32,
    /// Armour points for each type
    pub armours: [f32; ArmourKind::COUNT],
    /// needed for status bar
    pub total_armour: f32,
    /// Power ups. invinc and invis are tic counters.
    pub powers: [f32; Powerup::COUNT],
    /// Set of keys held
    pub keys: Keys,
    /// The position in `weapons` (`ready_wp`).
    pub ready_weapon: Option<usize>,
    /// -AJA- 1999/08/11: Now uses playerweapon_t.
    pub weapons: Vec<Option<HeldWeapon>>,
    /// for status bar: which numbers to light up
    pub available_weapons: [bool; 10],
    /// ammunition, one for each ammotype_e (except AM_NoAmmo)
    pub ammo: [Ammo; AmmoKind::COUNT],
    pub actions: PlayerActions,
    /// Frags, kills of other players.
    pub frags: i32,
    /// breathing support.  In air-less sectors, this is decremented on
    /// each tic.  When it reaches zero, the player starts choking (which
    /// hurts), and player drowns when health drops to zero.
    pub air_in_lungs: i32,
    // For screen flashing (red or bright).
    pub damage_count: i32,
    pub bonus_count: i32,
    /// how much damage was done (used for status bar)
    pub damage_pain: f32,
    /// Who did damage (`None` for floors/ceilings).
    pub attacker: Option<MobjId>,
    /// Overlay view sprites (gun, etc), in the order of [`WeaponLayer::ALL`].
    pub sprites: [WeaponSprite; WeaponLayer::ALL.len()],
}

impl PlayerAppearance {
    /// A player who has nothing and is not in a level.
    pub fn new(name: String, is_bot: bool) -> PlayerAppearance {
        PlayerAppearance {
            name,
            is_bot,
            mobj: None,
            actual_speed: 0.0,
            eye_height: Some(0.0),
            zoom_fov: 0,
            health: 0.0,
            armours: [0.0; ArmourKind::COUNT],
            total_armour: 0.0,
            powers: [0.0; Powerup::COUNT],
            keys: Keys::NONE,
            ready_weapon: None,
            weapons: vec![None; MAX_WEAPONS],
            available_weapons: [false; 10],
            ammo: [Ammo::default(); AmmoKind::COUNT],
            actions: PlayerActions::NONE,
            frags: 0,
            air_in_lungs: 0,
            damage_count: 0,
            bonus_count: 0,
            damage_pain: 0.0,
            attacker: None,
            sprites: [WeaponSprite::default(); WeaponLayer::ALL.len()],
        }
    }

    pub fn power(&self, powerup: Powerup) -> f32 {
        self.powers[powerup as usize]
    }

    pub fn sprite(&self, layer: WeaponLayer) -> &WeaponSprite {
        &self.sprites[layer as usize]
    }

    /// The weapon in the hands.
    pub fn held_weapon(&self) -> Option<&HeldWeapon> {
        self.weapons[self.ready_weapon?].as_ref()
    }

    /// Makes the change.  The result is false if this makes no difference, so that
    /// there is no need to tell others.
    pub fn apply(&mut self, event: &PlayerEvent) -> bool {
        match event {
            PlayerEvent::Joined(appearance) => replace(self, (**appearance).clone()),
            PlayerEvent::NameChanged(name) => replace(&mut self.name, name.clone()),
            PlayerEvent::MobjChanged(mobj) => replace(&mut self.mobj, *mobj),
            PlayerEvent::SpeedChanged(speed) => replace(&mut self.actual_speed, *speed),
            PlayerEvent::EyeHeightChanged(height) => replace(&mut self.eye_height, *height),
            PlayerEvent::ZoomChanged(zoom) => replace(&mut self.zoom_fov, *zoom),
            PlayerEvent::HealthChanged(health) => replace(&mut self.health, *health),
            PlayerEvent::ArmourChanged { kind, amount } => {
                replace(&mut self.armours[*kind as usize], *amount)
            }
            PlayerEvent::TotalArmourChanged(amount) => replace(&mut self.total_armour, *amount),
            PlayerEvent::PowerChanged { powerup, amount } => {
                replace(&mut self.powers[*powerup as usize], *amount)
            }
            PlayerEvent::KeysChanged(keys) => replace(&mut self.keys, *keys),
            PlayerEvent::WeaponChanged { slot, weapon } => {
                replace(&mut self.weapons[*slot], *weapon)
            }
            PlayerEvent::AvailableWeaponsChanged(keys) => {
                replace(&mut self.available_weapons, *keys)
            }
            PlayerEvent::AmmoChanged { kind, ammo } => {
                replace(&mut self.ammo[*kind as usize], *ammo)
            }
            PlayerEvent::ActionsChanged(actions) => replace(&mut self.actions, *actions),
            PlayerEvent::FragsChanged(frags) => replace(&mut self.frags, *frags),
            PlayerEvent::AirChanged(air) => replace(&mut self.air_in_lungs, *air),
            PlayerEvent::DamageCountChanged(count) => replace(&mut self.damage_count, *count),
            PlayerEvent::BonusCountChanged(count) => replace(&mut self.bonus_count, *count),
            PlayerEvent::DamagePainChanged(pain) => replace(&mut self.damage_pain, *pain),
            PlayerEvent::AttackerChanged(attacker) => replace(&mut self.attacker, *attacker),
            PlayerEvent::WeaponRaised(slot) => replace(&mut self.ready_weapon, *slot),
            PlayerEvent::WeaponStateEntered { layer, state, tics } => {
                let sprite = &mut self.sprites[*layer as usize];
                let changed = replace(&mut sprite.state, *state);
                replace(&mut sprite.tics, *tics) || changed
            }
            PlayerEvent::WeaponTicsChanged { layer, tics } => {
                replace(&mut self.sprites[*layer as usize].tics, *tics)
            }
            PlayerEvent::WeaponMoved { layer, x, y } => {
                let sprite = &mut self.sprites[*layer as usize];
                let changed = replace(&mut sprite.x, *x);
                replace(&mut sprite.y, *y) || changed
            }
            PlayerEvent::WeaponVisibilityChanged { layer, visibility } => {
                replace(&mut self.sprites[*layer as usize].visibility, *visibility)
            }
            // only the renderer keeps the skins
            PlayerEvent::WeaponSkinChanged { .. } | PlayerEvent::Removed => false,
        }
    }
}

/// Part of `pspdef_t`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WeaponSprite {
    /// current state.  `None` means not active
    pub state: Option<StateId>,
    /// time (in tics) remaining for current state
    pub tics: i32,
    // screen position values (0 is normal)
    pub x: f32,
    pub y: f32,
    /// translucency values: from 0 (invisible) to 1
    pub visibility: f32,
}

impl Default for WeaponSprite {
    fn default() -> WeaponSprite {
        WeaponSprite { state: None, tics: 0, x: 0.0, y: 0.0, visibility: 1.0 }
    }
}

/// Per-player Weapon Info. (`playerweapon_t`)
///
/// The skin of its model is only in the renderer, see
/// [`PlayerEvent::WeaponSkinChanged`](crate::domain::PlayerEvent).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HeldWeapon {
    pub weapon: WeaponId,
    /// player has this weapon.
    pub owned: bool,
    /// weapon is being removed (or upgraded) (`PLWEP_Removing`)
    pub removing: bool,
    /// current clip sizes
    pub clips: [i32; 2],
}

/// `playerammo_t`
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Ammo {
    /// amount of ammo available
    pub amount: i32,
    /// maximum ammo carryable
    pub limit: i32,
}

flag_set! {
    /// What the player is doing.  The scripts of the status bar can only ask for
    /// yes or no, so they do not get the counters behind it.
    ///
    /// Whether the player crouches or stands on the ground is known from the map object.
    PlayerActions {
        UNDER_WATER = 1 << 0;
        SWIMMING = 1 << 1;
        JUMPING = 1 << 2;
        ATTACKING = 1 << 3;
        /// The player has been attacking for two seconds or more.
        RAMPAGING = 1 << 4;
        GRINNING = 1 << 5;
        USING = 1 << 6;
        ACTION_1 = 1 << 7;
        ACTION_2 = 1 << 8;
        /// Another weapon was chosen, but is not ready yet.
        CHANGING_WEAPON = 1 << 9;
        /// The cheat for no damage is on.
        GOD_MODE = 1 << 10;
    }
}
