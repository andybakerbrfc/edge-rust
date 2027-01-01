//! Unit tests for `src/service/damage_fields.rs`.

use edge_core::domain::{Damage, LabelOffset};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

fn label(label: &str, offset: i32) -> Option<LabelOffset> {
    Some(LabelOffset { label: label.to_owned(), offset })
}

#[test]
fn all_fields_are_used() {
    let text = "[A] DAMAGE.VAL=5; DAMAGE.MAX=9; DAMAGE.ERROR=1; DAMAGE.DELAY=2T;
        DAMAGE.OBITUARY=OB; DAMAGE.PAIN_STATE=FOO; DAMAGE.DEATH_STATE=\"FOO:3\";";
    let definitions = load(&[(DefKind::Attacks, text)]);
    assert_eq!(definitions.attacks[0].damage, Damage {
        nominal: 5.0,
        linear_max: 9.0,
        error: 1.0,
        delay: 2,
        obituary: "OB".to_owned(),
        pain: label("FOO", 0),
        // The state with the label is number 1.
        death: label("FOO", 2),
        overkill: None,
        no_armour: false,
    });
}

#[test]
fn a_label_cannot_be_empty() {
    let error = apply_error(DefKind::Attacks, "[A] DAMAGE.PAIN_STATE=\":3\";");
    assert_eq!(error, "Bad State `:3'.");
}
