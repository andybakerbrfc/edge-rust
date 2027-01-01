//! Unit tests for `src/service/line_target.rs`.

use edge_core::domain::{
    Activators, ExitKind, ExtraFloorKind, Keys, LineTrigger, LineType, SlideKind, TeleportFlags,
    TriggerEffect, WallParts,
};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

fn line(fields: &str) -> LineType {
    load(&[(DefKind::Lines, &format!("[1] {fields}"))]).lines.remove(0)
}

fn error(fields: &str) -> String {
    apply_error(DefKind::Lines, &format!("[1] {fields}"))
}

#[test]
fn a_line_says_who_triggers_it_and_how() {
    let line = line("TYPE=PUSH; ACTIVATORS=PLAYER,MONSTER; COUNT=0; RADIUS_TRIGGER=ENABLE_TAGGED;");
    assert_eq!(line.trigger, LineTrigger::Pushable);
    assert_eq!(line.activators, Activators::PLAYER.and(Activators::MONSTER));
    assert_eq!(line.trigger_effect, TriggerEffect::Enable);
    // COUNT=0 means no limit.
    assert_eq!(line.count, -1);
}

#[test]
fn a_required_key_makes_the_others_unimportant() {
    let either = Keys::BLUE_CARD.and(Keys::RED_CARD);
    assert_eq!(line("KEYS=BLUE_CARD,RED_CARD;").keys, either);
    let all = Keys::BLUE_CARD.and(Keys::STRICTLY_ALL);
    assert_eq!(line("KEYS=+BLUE_CARD,RED_CARD;").keys, all);
    assert_eq!(line("KEYS=+BLUE_CARD,+RED_CARD;").keys, all.and(Keys::RED_CARD));
}

#[test]
fn old_scrollers_become_speeds() {
    let line = line("SCROLL=UP,RIGHT; SCROLLING_SPEED=2;");
    assert_eq!((line.scroll_x_speed, line.scroll_y_speed), (-2.0, 2.0));
}

#[test]
fn flags_are_added_and_none_clears_them() {
    assert_eq!(line("LINE_PARTS=LEFT,NO_LEFT_UPPER;").line_parts.bits(), 0x60);
    assert_eq!(line("LINE_PARTS=LEFT,NONE;").line_parts, WallParts::NONE);
    let special = line("TELEPORT_SPECIAL=PRESERVE;").teleport.special;
    assert!(special.contains(TeleportFlags::SAME_ABSOLUTE_DIRECTION));
}

#[test]
fn groups_have_their_own_fields() {
    let line = line("SLIDER.TYPE=CENTER; SLIDER.DISTANCE=50%; LADDER.HEIGHT=64;");
    assert_eq!((line.slider.kind, line.slider.distance), (SlideKind::Centre, 0.5));
    assert_eq!(line.ladder_height, 64.0);
}

#[test]
fn extra_floors_are_checked() {
    let thick = line("EXTRAFLOOR_TYPE=THICK; AUTO=TRUE;");
    assert!(thick.extra_floor.kind.contains(ExtraFloorKind::PRESENT) && !thick.automatic);
    assert_eq!(line("EXTRAFLOOR_TYPE=WATER;").extra_floor.kind, ExtraFloorKind::NONE);
    let message = "Extrafloor type missing THIN, THICK or LIQUID.";
    assert_eq!(error("EXTRAFLOOR_TYPE=WATER;"), message);
    let message = "FLOODER and NOSHADE tags cannot be used together.";
    assert_eq!(error("EXTRAFLOOR_TYPE=THIN,FLOODER,NOSHADE;"), message);
}

#[test]
fn friction_and_viscosity_have_limits() {
    let line = line("FRICTION=0; VISCOSITY=1;");
    assert_eq!((line.friction, line.viscosity, line.drag), (Some(0.05), Some(0.95), None));
}

#[test]
fn an_exit_to_a_hub_is_a_hub_exit() {
    assert_eq!(line("HUB_EXIT=3;").exit, ExitKind::Hub);
}

#[test]
fn wrong_names_and_numbers_are_mistakes() {
    assert_eq!(apply_error(DefKind::Lines, "[0]"), "Bad linetype number in lines.ddf: 0");
    assert_eq!(error("TEMPLATE=2;"), "Unknown linetype template: '2'");
    assert_eq!(error("TYPE=X;"), "Unknown Trigger type X");
    assert_eq!(error("KEYS=X;"), "Unknown key type X");
    assert_eq!(error("FOO=X;"), "Unknown lines.ddf command: FOO");
}
