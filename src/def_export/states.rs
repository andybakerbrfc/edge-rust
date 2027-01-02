//! The states of things and weapons.

use std::ffi::{c_char, c_int, c_void};
use std::ptr::null_mut;

use edge_core::domain::{
    Action, Become, LabelOffset, ModelFrame, State, StateGraphic, ThingAction, WeaponAction,
};

use super::things::export_label;
use super::{
    Exporter, bridge_add_model_name, bridge_add_sprite_name, bridge_new_thing_reference,
    bridge_resize_states, c_text, new_object, new_text, rgb, set_text, sound, state,
};
use crate::play::ddf::states::{SFF_Model, SFF_Unmapped, SFF_Weapon, act_become_info_t, state_t};
use crate::play::ddf::strent_c;
use crate::play::ddf::thing::label_offset_c;
use crate::play::p_action::{
    P_ActActivateLineType, P_ActBecome, P_ActBounceDisarm, P_ActBounceRearm, P_ActCheckActivity,
    P_ActCheckBlood, P_ActCheckMoving, P_ActClearInvuln, P_ActComboAttack, P_ActCreateSmokeTrail,
    P_ActDLightColour, P_ActDLightFade, P_ActDLightRandom, P_ActDLightSet, P_ActDamageExplosion,
    P_ActDie, P_ActDisableRadTrig, P_ActDropItem, P_ActEffectTracker, P_ActEnableRadTrig,
    P_ActExplode, P_ActFaceDir, P_ActFaceTarget, P_ActHomeToSpot, P_ActHomingProjectile, P_ActJump,
    P_ActKeenDie, P_ActKillSound, P_ActMakeActiveSound, P_ActMakeAmbientSound,
    P_ActMakeAmbientSoundRandom, P_ActMakeCloseAttemptSound, P_ActMakeDyingSound,
    P_ActMakeIntoCorpse, P_ActMakeOverKillSound, P_ActMakePainSound, P_ActMakeRangeAttemptSound,
    P_ActMeleeAttack, P_ActMlookFace, P_ActMlookTurn, P_ActMoveFwd, P_ActMoveRight, P_ActMoveUp,
    P_ActPathCheck, P_ActPathFollow, P_ActPlaySound, P_ActPlayerSupportLook,
    P_ActPlayerSupportMeander, P_ActRangeAttack, P_ActRefireCheck, P_ActReloadCheck,
    P_ActReloadReset, P_ActResetSpreadCount, P_ActResurrectChase, P_ActSetInvuln, P_ActSetSkin,
    P_ActSpareAttack, P_ActSpawn, P_ActStandardChase, P_ActStandardLook, P_ActStandardMeander,
    P_ActStopMoving, P_ActThrust, P_ActTouchyDisarm, P_ActTouchyRearm, P_ActTrackerActive,
    P_ActTrackerFollow, P_ActTrackerStart, P_ActTransAlternate, P_ActTransFade, P_ActTransLess,
    P_ActTransMore, P_ActTransSet, P_ActTurnDir, P_ActTurnRandom, P_ActWalkSoundChase,
};
use crate::play::p_enemy::{
    P_ActBrainDie, P_ActBrainMissileExplode, P_ActBrainScream, P_ActBrainSpit, P_ActCubeSpawn,
    P_ActPlayerScream,
};
use crate::play::p_mobj::mobj_t;
use crate::play::p_weapon::{
    A_CheckReload, A_CheckReloadSA, A_FriendJump, A_GunFlash, A_GunFlashSA, A_Light0, A_Light1,
    A_Light2, A_Lower, A_NoFire, A_NoFireReturn, A_NoFireReturnSA, A_NoFireSA, A_Raise, A_ReFire,
    A_ReFireSA, A_SFXWeapon1, A_SFXWeapon2, A_SFXWeapon3, A_SetCrosshair, A_TargetJump,
    A_WeaponDisableRadTrig, A_WeaponEject, A_WeaponEmpty, A_WeaponEnableRadTrig, A_WeaponJump,
    A_WeaponKick, A_WeaponKillSound, A_WeaponPlaySound, A_WeaponReady, A_WeaponSetSkin,
    A_WeaponShoot, A_WeaponShootSA, A_WeaponTransFade, A_WeaponTransSet, A_WeaponUnzoom,
};

type action_t = unsafe extern "C" fn(*mut mobj_t);

/// The names of sprites or models.  Number 0 is `!NULL!`, which C++ adds.
struct GraphicNames {
    names: Vec<String>,
    add: unsafe extern "C" fn(*const c_char),
}

impl GraphicNames {
    /// The number of a name (`AddSpriteName` and `AddModelName`).
    fn number(&mut self, name: Option<&String>) -> i16 {
        let Some(name) = name else {
            return 0; // SPR_NULL
        };
        // look backwards, assuming a recent sprite is more likely
        let known = self
            .names
            .iter()
            .rposition(|known| known.eq_ignore_ascii_case(name));
        let position = known.unwrap_or_else(|| {
            // not found, so insert it
            unsafe { (self.add)(c_text(name).as_ptr()) };
            self.names.push(name.clone());
            self.names.len() - 1
        });
        position as i16 + 1
    }
}

impl Exporter<'_> {
    pub(super) unsafe fn export_states(&self) {
        let models = &self.definitions.states;
        // number 0 is S_NULL
        let states = bridge_resize_states(models.len() as c_int + 1);
        let mut sprites = GraphicNames {
            names: Vec::new(),
            add: bridge_add_sprite_name,
        };
        let mut md2s = GraphicNames {
            names: Vec::new(),
            add: bridge_add_model_name,
        };
        for (i, model) in models.iter().enumerate() {
            let def = self.state(model, &mut sprites, &mut md2s);
            unsafe { states.add(i + 1).write(def) };
        }
    }

    fn state(&self, model: &State, sprites: &mut GraphicNames, md2s: &mut GraphicNames) -> state_t {
        let (sprite, frame, model_frame, mut flags) = match &model.graphic {
            StateGraphic::Sprite { name, frame } => (
                sprites.number(name.as_ref()),
                i16::from(*frame),
                null_mut(),
                0,
            ),
            StateGraphic::Model {
                name,
                frame: ModelFrame::Number(frame),
            } => (md2s.number(name.as_ref()), *frame, null_mut(), SFF_Model),
            StateGraphic::Model {
                name,
                frame: ModelFrame::Name(frame),
            } => {
                let flags = SFF_Model | SFF_Unmapped;
                (md2s.number(name.as_ref()), 0, new_text(frame), flags)
            }
        };
        if model.is_weapon {
            flags |= SFF_Weapon;
        }
        let action = model.action.as_ref().map(|action| match action {
            Action::Thing(action) => self.thing_action(action),
            Action::Weapon(action) => self.weapon_action(action),
        });
        state_t {
            sprite,
            frame,
            bright: i16::from(model.bright),
            flags: flags as i16,
            tics: model.tics,
            model_frame,
            label: model
                .label
                .as_ref()
                .map_or(null_mut(), |label| new_text(label)),
            action: action.map(|(function, _)| function),
            action_par: action.map_or(null_mut(), |(_, parameter)| parameter),
            nextstate: state(model.next),
            jumpstate: state(model.jump),
        }
    }

    fn thing_action(&self, action: &ThingAction) -> (action_t, *mut c_void) {
        match action {
            ThingAction::MakeCloseAttemptSound => (P_ActMakeCloseAttemptSound, null_mut()),
            ThingAction::ComboAttack => (P_ActComboAttack, null_mut()),
            ThingAction::FaceTarget => (P_ActFaceTarget, null_mut()),
            ThingAction::PlaySound(name) => (P_ActPlaySound, sound(name.as_ref()).cast()),
            ThingAction::KillSound => (P_ActKillSound, null_mut()),
            ThingAction::MakeAmbientSound => (P_ActMakeAmbientSound, null_mut()),
            ThingAction::MakeActiveSound => (P_ActMakeActiveSound, null_mut()),
            ThingAction::MakeAmbientSoundRandom => (P_ActMakeAmbientSoundRandom, null_mut()),
            ThingAction::MakeDyingSound => (P_ActMakeDyingSound, null_mut()),
            ThingAction::MakeIntoCorpse => (P_ActMakeIntoCorpse, null_mut()),
            ThingAction::MakeOverKillSound => (P_ActMakeOverKillSound, null_mut()),
            ThingAction::MakePainSound => (P_ActMakePainSound, null_mut()),
            ThingAction::PlayerScream => (P_ActPlayerScream, null_mut()),
            ThingAction::MeleeAttack(name) => (P_ActMeleeAttack, self.attack(name.as_ref()).cast()),
            ThingAction::RangeAttack(name) => (P_ActRangeAttack, self.attack(name.as_ref()).cast()),
            ThingAction::SpareAttack(name) => (P_ActSpareAttack, self.attack(name.as_ref()).cast()),
            ThingAction::MakeRangeAttemptSound => (P_ActMakeRangeAttemptSound, null_mut()),
            ThingAction::RefireCheck => (P_ActRefireCheck, null_mut()),
            ThingAction::ReloadCheck => (P_ActReloadCheck, null_mut()),
            ThingAction::ReloadReset => (P_ActReloadReset, null_mut()),
            ThingAction::StandardLook => (P_ActStandardLook, null_mut()),
            ThingAction::PlayerSupportLook => (P_ActPlayerSupportLook, null_mut()),
            ThingAction::StandardChase => (P_ActStandardChase, null_mut()),
            ThingAction::ResurrectChase => (P_ActResurrectChase, null_mut()),
            ThingAction::WalkSoundChase => (P_ActWalkSoundChase, null_mut()),
            ThingAction::StandardMeander => (P_ActStandardMeander, null_mut()),
            ThingAction::PlayerSupportMeander => (P_ActPlayerSupportMeander, null_mut()),
            ThingAction::DamageExplosion => (P_ActDamageExplosion, null_mut()),
            ThingAction::Thrust => (P_ActThrust, null_mut()),
            ThingAction::HomingProjectile => (P_ActHomingProjectile, null_mut()),
            ThingAction::ResetSpreadCount => (P_ActResetSpreadCount, null_mut()),
            ThingAction::CreateSmokeTrail => (P_ActCreateSmokeTrail, null_mut()),
            ThingAction::TrackerActive => (P_ActTrackerActive, null_mut()),
            ThingAction::TrackerFollow => (P_ActTrackerFollow, null_mut()),
            ThingAction::TrackerStart => (P_ActTrackerStart, null_mut()),
            ThingAction::EffectTracker => (P_ActEffectTracker, null_mut()),
            ThingAction::CheckBlood => (P_ActCheckBlood, null_mut()),
            ThingAction::CheckMoving => (P_ActCheckMoving, null_mut()),
            ThingAction::CheckActivity => (P_ActCheckActivity, null_mut()),
            ThingAction::Jump(value) => (P_ActJump, parameter(*value)),
            ThingAction::Become(value) => (P_ActBecome, become_parameter(value.as_ref())),
            ThingAction::Explode => (P_ActExplode, null_mut()),
            ThingAction::ActivateLineType(value) => {
                (P_ActActivateLineType, parameter(value.map(|(a, b)| [a, b])))
            }
            ThingAction::EnableRadTrig(value) => (P_ActEnableRadTrig, parameter(*value)),
            ThingAction::DisableRadTrig(value) => (P_ActDisableRadTrig, parameter(*value)),
            ThingAction::TouchyRearm => (P_ActTouchyRearm, null_mut()),
            ThingAction::TouchyDisarm => (P_ActTouchyDisarm, null_mut()),
            ThingAction::BounceRearm => (P_ActBounceRearm, null_mut()),
            ThingAction::BounceDisarm => (P_ActBounceDisarm, null_mut()),
            ThingAction::PathCheck => (P_ActPathCheck, null_mut()),
            ThingAction::PathFollow => (P_ActPathFollow, null_mut()),
            ThingAction::SetInvulnerable => (P_ActSetInvuln, null_mut()),
            ThingAction::ClearInvulnerable => (P_ActClearInvuln, null_mut()),
            ThingAction::DropItem(name) => (P_ActDropItem, thing_reference(name.as_ref())),
            ThingAction::Spawn(name) => (P_ActSpawn, thing_reference(name.as_ref())),
            ThingAction::TransSet(value) => (P_ActTransSet, parameter(*value)),
            ThingAction::TransFade(value) => (P_ActTransFade, parameter(*value)),
            ThingAction::TransMore(value) => (P_ActTransMore, parameter(*value)),
            ThingAction::TransLess(value) => (P_ActTransLess, parameter(*value)),
            ThingAction::TransAlternate(value) => (P_ActTransAlternate, parameter(*value)),
            ThingAction::DLightSet(value) => (P_ActDLightSet, parameter(*value)),
            ThingAction::DLightFade(value) => (P_ActDLightFade, parameter(*value)),
            ThingAction::DLightRandom(value) => {
                (P_ActDLightRandom, parameter(value.map(|(a, b)| [a, b])))
            }
            ThingAction::DLightColour(colour) => (P_ActDLightColour, parameter(colour.map(rgb))),
            ThingAction::SetSkin(value) => (P_ActSetSkin, parameter(*value)),
            ThingAction::FaceDir(angle) => (P_ActFaceDir, parameter(angle.map(|angle| angle.0))),
            ThingAction::TurnDir(angle) => (P_ActTurnDir, parameter(angle.map(|angle| angle.0))),
            ThingAction::TurnRandom(angle) => {
                (P_ActTurnRandom, parameter(angle.map(|angle| angle.0)))
            }
            ThingAction::MlookFace(value) => (P_ActMlookFace, parameter(*value)),
            ThingAction::MlookTurn(value) => (P_ActMlookTurn, parameter(*value)),
            ThingAction::MoveFwd(value) => (P_ActMoveFwd, parameter(*value)),
            ThingAction::MoveRight(value) => (P_ActMoveRight, parameter(*value)),
            ThingAction::MoveUp(value) => (P_ActMoveUp, parameter(*value)),
            ThingAction::StopMoving => (P_ActStopMoving, null_mut()),
            ThingAction::Die => (P_ActDie, null_mut()),
            ThingAction::KeenDie => (P_ActKeenDie, null_mut()),
            ThingAction::BrainSpit => (P_ActBrainSpit, null_mut()),
            ThingAction::CubeSpawn => (P_ActCubeSpawn, null_mut()),
            ThingAction::HomeToSpot => (P_ActHomeToSpot, null_mut()),
            ThingAction::BrainScream => (P_ActBrainScream, null_mut()),
            ThingAction::BrainMissileExplode => (P_ActBrainMissileExplode, null_mut()),
            ThingAction::BrainDie => (P_ActBrainDie, null_mut()),
        }
    }

    fn weapon_action(&self, action: &WeaponAction) -> (action_t, *mut c_void) {
        match action {
            WeaponAction::Raise => (A_Raise, null_mut()),
            WeaponAction::Lower => (A_Lower, null_mut()),
            WeaponAction::Ready => (A_WeaponReady, null_mut()),
            WeaponAction::Empty => (A_WeaponEmpty, null_mut()),
            WeaponAction::Shoot(name) => (A_WeaponShoot, self.attack(name.as_ref()).cast()),
            WeaponAction::Eject(name) => (A_WeaponEject, self.attack(name.as_ref()).cast()),
            WeaponAction::ReFire => (A_ReFire, null_mut()),
            WeaponAction::NoFire => (A_NoFire, null_mut()),
            WeaponAction::NoFireReturn => (A_NoFireReturn, null_mut()),
            WeaponAction::Kick(value) => (A_WeaponKick, parameter(*value)),
            WeaponAction::CheckReload => (A_CheckReload, null_mut()),
            WeaponAction::PlaySound(name) => (A_WeaponPlaySound, sound(name.as_ref()).cast()),
            WeaponAction::KillSound => (A_WeaponKillSound, null_mut()),
            WeaponAction::SetSkin(value) => (A_WeaponSetSkin, parameter(*value)),
            WeaponAction::Jump(value) => (A_WeaponJump, parameter(*value)),
            WeaponAction::Unzoom => (A_WeaponUnzoom, null_mut()),
            WeaponAction::EnableRadTrig(value) => (A_WeaponEnableRadTrig, parameter(*value)),
            WeaponAction::DisableRadTrig(value) => (A_WeaponDisableRadTrig, parameter(*value)),
            WeaponAction::ShootSecond(name) => (A_WeaponShootSA, self.attack(name.as_ref()).cast()),
            WeaponAction::ReFireSecond => (A_ReFireSA, null_mut()),
            WeaponAction::NoFireSecond => (A_NoFireSA, null_mut()),
            WeaponAction::NoFireReturnSecond => (A_NoFireReturnSA, null_mut()),
            WeaponAction::CheckReloadSecond => (A_CheckReloadSA, null_mut()),
            WeaponAction::GunFlash => (A_GunFlash, null_mut()),
            WeaponAction::GunFlashSecond => (A_GunFlashSA, null_mut()),
            WeaponAction::Light0 => (A_Light0, null_mut()),
            WeaponAction::Light1 => (A_Light1, null_mut()),
            WeaponAction::Light2 => (A_Light2, null_mut()),
            WeaponAction::TransSet(value) => (A_WeaponTransSet, parameter(*value)),
            WeaponAction::TransFade(value) => (A_WeaponTransFade, parameter(*value)),
            WeaponAction::SetCrosshair => (A_SetCrosshair, null_mut()),
            WeaponAction::TargetJump => (A_TargetJump, null_mut()),
            WeaponAction::FriendJump => (A_FriendJump, null_mut()),
            WeaponAction::Sound1 => (A_SFXWeapon1, null_mut()),
            WeaponAction::Sound2 => (A_SFXWeapon2, null_mut()),
            WeaponAction::Sound3 => (A_SFXWeapon3, null_mut()),
        }
    }
}

/// Null if there is no parameter.
fn parameter<T>(value: Option<T>) -> *mut c_void {
    value.map_or(null_mut(), |value| new_object(value).cast())
}

fn thing_reference(name: Option<&String>) -> *mut c_void {
    let Some(name) = name else {
        return null_mut();
    };
    unsafe { bridge_new_thing_reference(c_text(name).as_ptr()).cast() }
}

fn become_parameter(value: Option<&Become>) -> *mut c_void {
    let Some(Become { thing, start }) = value else {
        return null_mut();
    };
    let info = new_object(act_become_info_t {
        info: null_mut(),
        info_ref: strent_c { data: null_mut() },
        start: label_offset_c {
            label: strent_c { data: null_mut() },
            offset: 0,
        },
    });
    let start: &LabelOffset = start;
    unsafe {
        set_text(&raw mut (*info).info_ref, thing);
        export_label(&raw mut (*info).start, Some(start));
    }
    info.cast()
}
