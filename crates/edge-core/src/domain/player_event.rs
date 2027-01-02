use crate::domain::{
    Ammo, AmmoKind, ArmourKind, HeldWeapon, Keys, MobjId, PlayerActions, PlayerAppearance, Powerup,
    StateId,
};

/// The overlay sprites of the player's view (`psprnum_t`).
///
/// Overlay psprites are scaled shapes
/// drawn directly on the view screen,
/// coordinates are given for a 320*200 view screen.
///
/// C++ has a fourth one, `ps_NOT_USED`:
///
/// -AJA- Savegame code relies on NUMPSPRITES == 4.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WeaponLayer {
    Weapon,
    Flash,
    Crosshair,
}

impl WeaponLayer {
    /// The order is significant: the last one is drawn on top.
    pub const ALL: [WeaponLayer; 3] =
        [WeaponLayer::Weapon, WeaponLayer::Flash, WeaponLayer::Crosshair];
}

/// A change of a player which can be seen.
///
/// The values are always the new ones, not differences.  They are described in
/// [`PlayerAppearance`].
#[derive(Clone, Debug, PartialEq)]
pub enum PlayerEvent {
    /// The player is in the game from now on.  This is always the first event of a
    /// player.  It is sent again after loading a savegame.
    Joined(Box<PlayerAppearance>),
    /// The player has left the game.  This is always the last event of a player.
    Removed,
    NameChanged(String),
    /// The player controls this map object.
    MobjChanged(Option<MobjId>),
    SpeedChanged(f32),
    EyeHeightChanged(Option<f32>),
    ZoomChanged(i32),

    // ---- Health and belongings ----
    HealthChanged(f32),
    ArmourChanged { kind: ArmourKind, amount: f32 },
    TotalArmourChanged(f32),
    PowerChanged { powerup: Powerup, amount: f32 },
    KeysChanged(Keys),
    AmmoChanged { kind: AmmoKind, ammo: Ammo },
    /// The weapon in this slot was found, lost, loaded or fired.
    WeaponChanged { slot: usize, weapon: Option<HeldWeapon> },
    AvailableWeaponsChanged([bool; 10]),
    AirChanged(i32),

    // ---- What happens to the player ----
    ActionsChanged(PlayerActions),
    FragsChanged(i32),
    DamageCountChanged(i32),
    BonusCountChanged(i32),
    DamagePainChanged(f32),
    AttackerChanged(Option<MobjId>),

    // ---- The weapon on the screen ----
    /// The weapon in this slot is brought up.  Its model does not change gradually from
    /// the last one.  This is also sent if it is the same weapon.
    WeaponRaised(Option<usize>),
    /// The model of the weapon in this slot has another skin from now on.
    WeaponSkinChanged { slot: usize, skin: i32 },
    /// A part of the weapon enters a state, or is no longer shown.  This is also sent if
    /// it is the same state.
    WeaponStateEntered { layer: WeaponLayer, state: Option<StateId>, tics: i32 },
    /// The number of tics left in the same state.
    WeaponTicsChanged { layer: WeaponLayer, tics: i32 },
    WeaponMoved { layer: WeaponLayer, x: f32, y: f32 },
    WeaponVisibilityChanged { layer: WeaponLayer, visibility: f32 },
}
