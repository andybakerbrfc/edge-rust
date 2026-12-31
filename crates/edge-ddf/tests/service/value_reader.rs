//! Unit tests for `src/service/value_reader.rs`.

use edge_core::domain::{Definitions, Switch};
use edge_ddf::domain::DefKind;
use edge_parse::domain::Strictness;

use crate::common::{apply, apply_error};

fn switch(fields: &str) -> Switch {
    let mut definitions = Definitions::default();
    let text = format!("[A] ON_TEXTURE=X; OFF_TEXTURE=Y;\n{fields}");
    apply(DefKind::Switches, &text, Strictness::Silent, &mut definitions).unwrap();
    definitions.switches.remove(0)
}

fn error(fields: &str) -> String {
    apply_error(DefKind::Switches, &format!("[A] ON_TEXTURE=X; OFF_TEXTURE=Y;\n{fields}"))
}

#[test]
fn times_are_seconds_or_tics() {
    for (text, tics) in [("2", 70), ("0.5", 17), ("9T", 9), ("0x10T", 16), ("MAXT", i32::MAX)] {
        assert_eq!(switch(&format!("TIME={text};")).time, tics, "{text}");
    }
}

#[test]
fn a_wrong_number_leaves_the_old_value() {
    assert_eq!(switch("TIME=9T; TIME=TEN;").time, 9);
    assert_eq!(error("TIME=TEN;"), "Bad numeric value: TEN");
    assert_eq!(error("TIME=SOON;"), "Bad time value: SOON");
}

#[test]
fn times_which_are_too_large_become_negative_like_in_cpp() {
    assert_eq!(error("TIME=99999999999;"), "Bad time value for switch: -2147483648");
}

#[test]
fn lump_names_can_have_nine_characters() {
    assert_eq!(switch("ON_TEXTURE=ABCDEFGHI;").on_texture, "ABCDEFGHI");
    assert_eq!(
        error("ON_TEXTURE=ABCDEFGHI;"),
        "Name ABCDEFGHI too long (should be 8 characters or less)"
    );
    assert_eq!(
        error("ON_TEXTURE=ABCDEFGHIJ;"),
        "Name ABCDEFGHIJ too long (must be 8 characters or less)"
    );
}

#[test]
fn the_sound_null_is_no_sound() {
    assert_eq!(switch("ON_SOUND=P; ON_SOUND=\"null\";").on_sound, None);
}

#[test]
fn a_mistake_names_its_line_and_entry() {
    let mut definitions = Definitions::default();
    let text = "[A]\nTIME=\nSOON;";
    let result = apply(DefKind::Switches, text, Strictness::Strict, &mut definitions);
    // The first line is the marker.
    let error = result.unwrap_err();
    assert!(error.contains("line 4") && error.contains("[A]"), "{error}");
}
