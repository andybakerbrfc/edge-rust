use edge_core::domain::{ThingAction, WeaponAction};
use edge_parse::domain::SourceProblem;

use crate::service::state_reader::Argument;

/// The name of an action in the states of a thing or weapon (`actioncode_t`).
pub struct ActionName {
    pub name: &'static str,
    pub parameter: Parameter,
}

/// Creates an action from the text in its brackets.
///
/// -AJA- 1999/08/09: This function handles the argument when brackets
/// are present (e.g. "WEAPON_SHOOT(FIREBALL)").  NULL if unused.
pub enum Parameter {
    /// `NOTHING`
    Nothing,
    Thing(fn(&mut Argument) -> Result<ThingAction, SourceProblem>),
    Weapon(fn(&mut Argument) -> Result<WeaponAction, SourceProblem>),
}

const fn thing(
    name: &'static str,
    make: fn(&mut Argument) -> Result<ThingAction, SourceProblem>,
) -> ActionName {
    ActionName { name, parameter: Parameter::Thing(make) }
}

const fn weapon(
    name: &'static str,
    make: fn(&mut Argument) -> Result<WeaponAction, SourceProblem>,
) -> ActionName {
    ActionName { name, parameter: Parameter::Weapon(make) }
}

/// `thing_actions`
///
/// -KM- 1998/11/25 Added weapon functions.
/// -AJA- 1999/08/09: Moved this here from p_action.h, and added an extra
/// field `handle_arg' for things like "WEAPON_SHOOT(FIREBALL)".
pub const THING_ACTIONS: &[ActionName] = &[
    ActionName { name: "NOTHING", parameter: Parameter::Nothing },
    thing("CLOSEATTEMPTSND", |_| Ok(ThingAction::MakeCloseAttemptSound)),
    thing("COMBOATTACK", |_| Ok(ThingAction::ComboAttack)),
    thing("FACETARGET", |_| Ok(ThingAction::FaceTarget)),
    thing("PLAYSOUND", |a| a.sound().map(ThingAction::PlaySound)),
    thing("KILLSOUND", |_| Ok(ThingAction::KillSound)),
    thing("MAKESOUND", |_| Ok(ThingAction::MakeAmbientSound)),
    thing("MAKEACTIVESOUND", |_| Ok(ThingAction::MakeActiveSound)),
    thing("MAKESOUNDRANDOM", |_| Ok(ThingAction::MakeAmbientSoundRandom)),
    thing("MAKEDEATHSOUND", |_| Ok(ThingAction::MakeDyingSound)),
    thing("MAKEDEAD", |_| Ok(ThingAction::MakeIntoCorpse)),
    thing("MAKEOVERKILLSOUND", |_| Ok(ThingAction::MakeOverKillSound)),
    thing("MAKEPAINSOUND", |_| Ok(ThingAction::MakePainSound)),
    thing("PLAYER_SCREAM", |_| Ok(ThingAction::PlayerScream)),
    thing("CLOSE_ATTACK", |a| a.attack().map(ThingAction::MeleeAttack)),
    thing("RANGE_ATTACK", |a| a.attack().map(ThingAction::RangeAttack)),
    thing("SPARE_ATTACK", |a| a.attack().map(ThingAction::SpareAttack)),
    thing("RANGEATTEMPTSND", |_| Ok(ThingAction::MakeRangeAttemptSound)),
    thing("REFIRE_CHECK", |_| Ok(ThingAction::RefireCheck)),
    thing("RELOAD_CHECK", |_| Ok(ThingAction::ReloadCheck)),
    thing("RELOAD_RESET", |_| Ok(ThingAction::ReloadReset)),
    thing("LOOKOUT", |_| Ok(ThingAction::StandardLook)),
    thing("SUPPORT_LOOKOUT", |_| Ok(ThingAction::PlayerSupportLook)),
    thing("CHASE", |_| Ok(ThingAction::StandardChase)),
    thing("RESCHASE", |_| Ok(ThingAction::ResurrectChase)),
    thing("WALKSOUND_CHASE", |_| Ok(ThingAction::WalkSoundChase)),
    thing("MEANDER", |_| Ok(ThingAction::StandardMeander)),
    thing("SUPPORT_MEANDER", |_| Ok(ThingAction::PlayerSupportMeander)),
    thing("EXPLOSIONDAMAGE", |_| Ok(ThingAction::DamageExplosion)),
    thing("THRUST", |_| Ok(ThingAction::Thrust)),
    thing("TRACER", |_| Ok(ThingAction::HomingProjectile)),
    thing("RANDOM_TRACER", |_| Ok(ThingAction::HomingProjectile)), // same as above
    thing("RESET_SPREADER", |_| Ok(ThingAction::ResetSpreadCount)),
    thing("SMOKING", |_| Ok(ThingAction::CreateSmokeTrail)),
    thing("TRACKERACTIVE", |_| Ok(ThingAction::TrackerActive)),
    thing("TRACKERFOLLOW", |_| Ok(ThingAction::TrackerFollow)),
    thing("TRACKERSTART", |_| Ok(ThingAction::TrackerStart)),
    thing("EFFECTTRACKER", |_| Ok(ThingAction::EffectTracker)),
    thing("CHECKBLOOD", |_| Ok(ThingAction::CheckBlood)),
    thing("CHECKMOVING", |_| Ok(ThingAction::CheckMoving)),
    thing("CHECK_ACTIVITY", |_| Ok(ThingAction::CheckActivity)),
    thing("JUMP", |a| a.jump().map(ThingAction::Jump)),
    thing("BECOME", |a| a.become_thing().map(ThingAction::Become)),
    thing("EXPLODE", |_| Ok(ThingAction::Explode)),
    thing("ACTIVATE_LINETYPE", |a| a.integers().map(ThingAction::ActivateLineType)),
    thing("RTS_ENABLE_TAGGED", |a| a.integer().map(ThingAction::EnableRadTrig)),
    thing("RTS_DISABLE_TAGGED", |a| a.integer().map(ThingAction::DisableRadTrig)),
    thing("TOUCHY_REARM", |_| Ok(ThingAction::TouchyRearm)),
    thing("TOUCHY_DISARM", |_| Ok(ThingAction::TouchyDisarm)),
    thing("BOUNCE_REARM", |_| Ok(ThingAction::BounceRearm)),
    thing("BOUNCE_DISARM", |_| Ok(ThingAction::BounceDisarm)),
    thing("PATH_CHECK", |_| Ok(ThingAction::PathCheck)),
    thing("PATH_FOLLOW", |_| Ok(ThingAction::PathFollow)),
    thing("SET_INVULNERABLE", |_| Ok(ThingAction::SetInvulnerable)),
    thing("CLEAR_INVULNERABLE", |_| Ok(ThingAction::ClearInvulnerable)),
    thing("DROPITEM", |a| a.thing().map(ThingAction::DropItem)),
    thing("SPAWN", |a| a.thing().map(ThingAction::Spawn)),
    thing("TRANS_SET", |a| a.percent().map(ThingAction::TransSet)),
    thing("TRANS_FADE", |a| a.percent().map(ThingAction::TransFade)),
    thing("TRANS_MORE", |a| a.percent().map(ThingAction::TransMore)),
    thing("TRANS_LESS", |a| a.percent().map(ThingAction::TransLess)),
    thing("TRANS_ALTERNATE", |a| a.percent().map(ThingAction::TransAlternate)),
    thing("DLIGHT_SET", |a| a.integer().map(ThingAction::DLightSet)),
    thing("DLIGHT_FADE", |a| a.integer().map(ThingAction::DLightFade)),
    thing("DLIGHT_RANDOM", |a| a.integers().map(ThingAction::DLightRandom)),
    thing("DLIGHT_COLOUR", |a| a.colour().map(ThingAction::DLightColour)),
    thing("SET_SKIN", |a| a.integer().map(ThingAction::SetSkin)),
    thing("FACE", |a| a.angle().map(ThingAction::FaceDir)),
    thing("TURN", |a| a.angle().map(ThingAction::TurnDir)),
    thing("TURN_RANDOM", |a| a.angle().map(ThingAction::TurnRandom)),
    thing("MLOOK_FACE", |a| a.slope().map(ThingAction::MlookFace)),
    thing("MLOOK_TURN", |a| a.slope().map(ThingAction::MlookTurn)),
    thing("MOVE_FWD", |a| a.float().map(ThingAction::MoveFwd)),
    thing("MOVE_RIGHT", |a| a.float().map(ThingAction::MoveRight)),
    thing("MOVE_UP", |a| a.float().map(ThingAction::MoveUp)),
    thing("STOP", |_| Ok(ThingAction::StopMoving)),
    // Boom/MBF compatibility
    thing("DIE", |_| Ok(ThingAction::Die)),
    thing("KEEN_DIE", |_| Ok(ThingAction::KeenDie)),
    // bossbrain actions
    thing("BRAINSPIT", |_| Ok(ThingAction::BrainSpit)),
    thing("CUBESPAWN", |_| Ok(ThingAction::CubeSpawn)),
    thing("CUBETRACER", |_| Ok(ThingAction::HomeToSpot)),
    thing("BRAINSCREAM", |_| Ok(ThingAction::BrainScream)),
    thing("BRAINMISSILEEXPLODE", |_| Ok(ThingAction::BrainMissileExplode)),
    thing("BRAINDIE", |_| Ok(ThingAction::BrainDie)),
    // -AJA- backwards compatibility cruft...
    thing("VARIEDEXPDAMAGE", |_| Ok(ThingAction::DamageExplosion)),
    thing("VARIED_THRUST", |_| Ok(ThingAction::Thrust)),
];

/// `weapon_actions`
pub const WEAPON_ACTIONS: &[ActionName] = &[
    ActionName { name: "NOTHING", parameter: Parameter::Nothing },
    weapon("RAISE", |_| Ok(WeaponAction::Raise)),
    weapon("LOWER", |_| Ok(WeaponAction::Lower)),
    weapon("READY", |_| Ok(WeaponAction::Ready)),
    weapon("EMPTY", |_| Ok(WeaponAction::Empty)),
    weapon("SHOOT", |a| a.attack().map(WeaponAction::Shoot)),
    weapon("EJECT", |a| a.attack().map(WeaponAction::Eject)),
    weapon("REFIRE", |_| Ok(WeaponAction::ReFire)),
    weapon("NOFIRE", |_| Ok(WeaponAction::NoFire)),
    weapon("NOFIRE_RETURN", |_| Ok(WeaponAction::NoFireReturn)),
    weapon("KICK", |a| a.float().map(WeaponAction::Kick)),
    weapon("CHECKRELOAD", |_| Ok(WeaponAction::CheckReload)),
    weapon("PLAYSOUND", |a| a.sound().map(WeaponAction::PlaySound)),
    weapon("KILLSOUND", |_| Ok(WeaponAction::KillSound)),
    weapon("SET_SKIN", |a| a.integer().map(WeaponAction::SetSkin)),
    weapon("JUMP", |a| a.jump().map(WeaponAction::Jump)),
    weapon("UNZOOM", |_| Ok(WeaponAction::Unzoom)),
    weapon("RTS_ENABLE_TAGGED", |a| a.integer().map(WeaponAction::EnableRadTrig)),
    weapon("RTS_DISABLE_TAGGED", |a| a.integer().map(WeaponAction::DisableRadTrig)),
    weapon("SEC_SHOOT", |a| a.attack().map(WeaponAction::ShootSecond)),
    weapon("SEC_REFIRE", |_| Ok(WeaponAction::ReFireSecond)),
    weapon("SEC_NOFIRE", |_| Ok(WeaponAction::NoFireSecond)),
    weapon("SEC_NOFIRE_RETURN", |_| Ok(WeaponAction::NoFireReturnSecond)),
    weapon("SEC_CHECKRELOAD", |_| Ok(WeaponAction::CheckReloadSecond)),
    // flash-related actions
    weapon("FLASH", |_| Ok(WeaponAction::GunFlash)),
    weapon("SEC_FLASH", |_| Ok(WeaponAction::GunFlashSecond)),
    weapon("LIGHT0", |_| Ok(WeaponAction::Light0)),
    weapon("LIGHT1", |_| Ok(WeaponAction::Light1)),
    weapon("LIGHT2", |_| Ok(WeaponAction::Light2)),
    weapon("TRANS_SET", |a| a.percent().map(WeaponAction::TransSet)),
    weapon("TRANS_FADE", |a| a.percent().map(WeaponAction::TransFade)),
    // crosshair-related actions
    weapon("SETCROSS", |a| a.frame().map(|()| WeaponAction::SetCrosshair)),
    weapon("TARGET_JUMP", |a| a.frame().map(|()| WeaponAction::TargetJump)),
    weapon("FRIEND_JUMP", |a| a.frame().map(|()| WeaponAction::FriendJump)),
    // -AJA- backwards compatibility cruft...
    weapon("SOUND1", |_| Ok(WeaponAction::Sound1)),
    weapon("SOUND2", |_| Ok(WeaponAction::Sound2)),
    weapon("SOUND3", |_| Ok(WeaponAction::Sound3)),
];
