//! Unit tests for `src/service/action_names.rs`.

use edge_core::domain::{Action, Angle, Colour, ThingAction, WeaponAction};
use edge_ddf::domain::DefKind;

use crate::common::load;

fn thing_action(text: &str) -> Option<Action> {
    let attack = (DefKind::Attacks, "[CLAW] DAMAGE=1;");
    let thing = format!("[A] STATES(IDLE)=POSS:A:1:NORMAL:{text};");
    load(&[attack, (DefKind::Things, &thing)]).states.remove(0).action
}

fn weapon_action(text: &str) -> Option<Action> {
    let weapon = format!("[A] STATES(READY)=POSS:A:1:NORMAL:{text};");
    load(&[(DefKind::Weapons, &weapon)]).states.remove(0).action
}

#[test]
fn each_action_has_its_own_kind_of_parameter() {
    for (text, expected) in [
        ("CHASE", ThingAction::StandardChase),
        ("CLOSE_ATTACK(CLAW)", ThingAction::MeleeAttack(Some("CLAW".to_owned()))),
        ("PLAYSOUND(P)", ThingAction::PlaySound(Some("P".to_owned()))),
        ("SPAWN(IMP)", ThingAction::Spawn(Some("IMP".to_owned()))),
        ("RTS_ENABLE_TAGGED(0x10)", ThingAction::EnableRadTrig(Some(16))),
        ("ACTIVATE_LINETYPE(5,7)", ThingAction::ActivateLineType(Some((5, 7)))),
        ("TRANS_SET(50%)", ThingAction::TransSet(Some(0.5))),
        ("FACE(90)", ThingAction::FaceDir(Some(Angle::QUARTER))),
        ("MLOOK_FACE(45)", ThingAction::MlookFace(Some(1.0))),
        ("MOVE_FWD(1.5)", ThingAction::MoveFwd(Some(1.5))),
        ("DLIGHT_COLOUR(#FFFFFF)", ThingAction::DLightColour(Some(Some(Colour::WHITE)))),
        ("VARIED_THRUST", ThingAction::Thrust),
        // without a parameter
        ("MOVE_FWD", ThingAction::MoveFwd(None)),
    ] {
        assert_eq!(thing_action(text), Some(Action::Thing(expected)), "{text}");
    }
    assert_eq!(thing_action("NOTHING"), None);
}

#[test]
fn weapons_have_other_actions() {
    for (text, expected) in [
        ("READY", WeaponAction::Ready),
        ("KICK(2)", WeaponAction::Kick(Some(2.0))),
        ("SEC_REFIRE", WeaponAction::ReFireSecond),
        ("SETCROSS(READY)", WeaponAction::SetCrosshair),
    ] {
        assert_eq!(weapon_action(text), Some(Action::Weapon(expected)), "{text}");
    }
    // This is one of things.
    assert_eq!(weapon_action("CHASE"), None);
}
