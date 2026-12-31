//! Unit tests for `src/service/switch_target.rs`.

use edge_core::domain::{Definitions, Switch};
use edge_ddf::domain::DefKind;
use edge_parse::domain::Strictness;

use crate::common::{apply, apply_error};

fn switches(text: &str) -> Vec<Switch> {
    let mut definitions = Definitions::default();
    apply(DefKind::Switches, text, Strictness::Silent, &mut definitions).unwrap();
    definitions.switches
}

fn error(text: &str) -> String {
    apply_error(DefKind::Switches, text)
}

#[test]
fn all_fields_are_used() {
    let list = switches("[A] ON_TEXTURE=X; OFF_TEXTURE=Y; ON_SOUND=P; OFF_SOUND=Q; TIME=2;");
    assert_eq!(list, [Switch {
        name: "A".to_owned(),
        on_texture: "X".to_owned(),
        off_texture: "Y".to_owned(),
        on_sound: Some("P".to_owned()),
        off_sound: Some("Q".to_owned()),
        time: 70,
    }]);
}

#[test]
fn the_old_field_sound_is_the_on_sound() {
    let list = switches("[A] ON_TEXTURE=X; OFF_TEXTURE=Y; SOUND=P;");
    assert_eq!((list[0].on_sound.as_deref(), &list[0].off_sound), (Some("P"), &None));
}

#[test]
fn incomplete_switches_are_errors() {
    assert_eq!(error("[]"), "New switch entry is missing a name!");
    assert_eq!(error("[A] OFF_TEXTURE=Y;"), "Missing first name for switch.");
    assert_eq!(error("[A] ON_TEXTURE=X;"), "Missing last name for switch.");
    assert_eq!(
        error("[A] ON_TEXTURE=X; OFF_TEXTURE=Y; TIME=0;"),
        "Bad time value for switch: 0"
    );
}
