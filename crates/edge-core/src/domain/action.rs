use crate::domain::{Angle, Colour, LabelOffset};

/// What happens when a state begins.  The engine has one function for each.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Thing(ThingAction),
    Weapon(WeaponAction),
}

/// The actions of things and attacks.  The names are those of the C++ functions
/// without `P_Act`.
///
/// Something in brackets is a parameter.  It is `None` if the definition does not
/// contain it.
#[derive(Clone, Debug, PartialEq)]
pub enum ThingAction {
    MakeCloseAttemptSound,
    ComboAttack,
    FaceTarget,
    /// The name of a sound.
    PlaySound(Option<String>),
    KillSound,
    MakeAmbientSound,
    MakeActiveSound,
    MakeAmbientSoundRandom,
    MakeDyingSound,
    MakeIntoCorpse,
    MakeOverKillSound,
    MakePainSound,
    PlayerScream,
    /// The name of an attack.
    MeleeAttack(Option<String>),
    /// The name of an attack.
    RangeAttack(Option<String>),
    /// The name of an attack.
    SpareAttack(Option<String>),
    MakeRangeAttemptSound,
    RefireCheck,
    ReloadCheck,
    ReloadReset,
    StandardLook,
    PlayerSupportLook,
    StandardChase,
    ResurrectChase,
    WalkSoundChase,
    StandardMeander,
    PlayerSupportMeander,
    DamageExplosion,
    Thrust,
    HomingProjectile,
    ResetSpreadCount,
    CreateSmokeTrail,
    TrackerActive,
    TrackerFollow,
    TrackerStart,
    EffectTracker,
    CheckBlood,
    CheckMoving,
    CheckActivity,
    /// Goes to the state [`State::jump`](crate::domain::State::jump) with this chance.
    Jump(Option<f32>),
    Become(Option<Become>),
    Explode,
    /// The number of a line type, and a tag.
    ActivateLineType(Option<(i32, i32)>),
    /// The tag of scripts.
    EnableRadTrig(Option<i32>),
    /// The tag of scripts.
    DisableRadTrig(Option<i32>),
    TouchyRearm,
    TouchyDisarm,
    BounceRearm,
    BounceDisarm,
    PathCheck,
    PathFollow,
    SetInvulnerable,
    ClearInvulnerable,
    /// The name of a thing.
    DropItem(Option<String>),
    /// The name of a thing.
    Spawn(Option<String>),
    TransSet(Option<f32>),
    TransFade(Option<f32>),
    TransMore(Option<f32>),
    TransLess(Option<f32>),
    TransAlternate(Option<f32>),
    DLightSet(Option<i32>),
    DLightFade(Option<i32>),
    DLightRandom(Option<(i32, i32)>),
    /// The inner value is `None` for the colour `NONE`.
    DLightColour(Option<Option<Colour>>),
    SetSkin(Option<i32>),
    FaceDir(Option<Angle>),
    TurnDir(Option<Angle>),
    TurnRandom(Option<Angle>),
    /// A slope.
    MlookFace(Option<f32>),
    /// A slope.
    MlookTurn(Option<f32>),
    MoveFwd(Option<f32>),
    MoveRight(Option<f32>),
    MoveUp(Option<f32>),
    StopMoving,
    // Boom/MBF compatibility
    Die,
    KeenDie,
    // bossbrain actions
    BrainSpit,
    CubeSpawn,
    HomeToSpot,
    BrainScream,
    BrainMissileExplode,
    BrainDie,
}

/// Info for the BECOME action (`act_become_info_t`)
#[derive(Clone, Debug, PartialEq)]
pub struct Become {
    /// The name of a thing.
    pub thing: String,
    pub start: LabelOffset,
}

/// The actions of weapons.  The names are those of the C++ functions without `A_`
/// and `Weapon`.
#[derive(Clone, Debug, PartialEq)]
pub enum WeaponAction {
    Raise,
    Lower,
    Ready,
    Empty,
    /// The name of an attack.
    Shoot(Option<String>),
    /// The name of an attack.
    Eject(Option<String>),
    ReFire,
    NoFire,
    NoFireReturn,
    Kick(Option<f32>),
    CheckReload,
    /// The name of a sound.
    PlaySound(Option<String>),
    KillSound,
    SetSkin(Option<i32>),
    /// Goes to the state [`State::jump`](crate::domain::State::jump) with this chance.
    Jump(Option<f32>),
    Unzoom,
    /// The tag of scripts.
    EnableRadTrig(Option<i32>),
    /// The tag of scripts.
    DisableRadTrig(Option<i32>),
    /// The name of an attack.
    ShootSecond(Option<String>),
    ReFireSecond,
    NoFireSecond,
    NoFireReturnSecond,
    CheckReloadSecond,
    // flash-related actions
    GunFlash,
    GunFlashSecond,
    Light0,
    Light1,
    Light2,
    TransSet(Option<f32>),
    TransFade(Option<f32>),
    // crosshair-related actions
    //
    // They use `State::jump`.
    SetCrosshair,
    TargetJump,
    FriendJump,
    // -AJA- backwards compatibility cruft...
    Sound1,
    Sound2,
    Sound3,
}
