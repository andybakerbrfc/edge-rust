//! Unit tests for `src/service/animation_target.rs`.

use edge_core::domain::{Animation, AnimationKind, Definitions};
use edge_ddf::domain::DefKind;
use edge_parse::domain::Strictness;

use crate::common::{apply, apply_error};

fn animations(text: &str) -> Vec<Animation> {
    let mut definitions = Definitions::default();
    apply(DefKind::Animations, text, Strictness::Silent, &mut definitions).unwrap();
    definitions.animations
}

fn error(text: &str) -> String {
    apply_error(DefKind::Animations, text)
}

#[test]
fn all_fields_are_used() {
    let list = animations("[A] TYPE=FLAT; FIRST=\"F1\"; LAST=\"F3\"; SPEED=4T; [B] SEQUENCE=X,Y;");
    let a = &list[0];
    assert_eq!((a.kind, a.speed), (AnimationKind::Flat, 4));
    assert_eq!((a.first.as_str(), a.last.as_str()), ("F1", "F3"));
    assert_eq!(list[1], Animation {
        sequence: vec!["X".to_owned(), "Y".to_owned()],
        ..Animation::new("B".to_owned())
    });
}

#[test]
fn mistakes_which_can_be_ignored_have_a_replacement() {
    let list = animations("[] SEQUENCE=X; TYPE=BOGUS; SPEED=0T;");
    assert_eq!(list[0].name, "ANIM_WITH_NO_NAME");
    assert_eq!((list[0].kind, list[0].speed), (AnimationKind::Flat, 8));

    assert_eq!(error("[] SEQUENCE=X;"), "New anim entry is missing a name!");
    assert_eq!(error("[A] TYPE=BOGUS;"), "Unknown animation type: BOGUS");
    assert_eq!(error("[A] SPEED=0T;"), "Bad TICS value for anim: 0");
}

#[test]
fn pictures_are_required() {
    assert_eq!(error("[A] FIRST=X;"), "Missing animation sequence.");
    assert_eq!(
        error("[A] TYPE=GRAPHIC; FIRST=X; LAST=Y;"),
        "TYPE=GRAPHIC animations must use the SEQUENCE command."
    );
}
