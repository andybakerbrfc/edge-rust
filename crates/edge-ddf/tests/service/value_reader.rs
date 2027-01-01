//! Unit tests for `src/service/value_reader.rs`.

use edge_core::domain::{Definitions, Sound, Switch};
use edge_ddf::domain::DefKind;
use edge_parse::domain::Strictness;

use crate::common::{apply, apply_error, with_sounds};

fn switch(fields: &str) -> Switch {
    let mut definitions = with_sounds();
    let text = format!("[A] ON_TEXTURE=X; OFF_TEXTURE=Y;\n{fields}");
    apply(DefKind::Switches, &text, Strictness::Silent, &mut definitions).unwrap();
    definitions.switches.remove(0)
}

fn error(fields: &str) -> String {
    apply_error(DefKind::Switches, &format!("[A] ON_TEXTURE=X; OFF_TEXTURE=Y;\n{fields}"))
}

/// A sound with these fields.
fn sound(fields: &str) -> Sound {
    let mut definitions = Definitions::default();
    let text = format!("[A] LUMP_NAME=X;\n{fields}");
    apply(DefKind::Sounds, &text, Strictness::Silent, &mut definitions).unwrap();
    definitions.sounds.remove(0)
}

fn sound_error(fields: &str) -> String {
    apply_error(DefKind::Sounds, &format!("[A] LUMP_NAME=X;\n{fields}"))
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
    for time in ["99999999999", "INF", "NAN"] {
        let message = "Bad time value for switch: -2147483648";
        assert_eq!(error(&format!("TIME={time};")), message, "{time}");
    }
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
fn an_unknown_sound_is_a_mistake() {
    assert_eq!(error("ON_SOUND=NINELETTERS;"), "Unknown SFX: 'NINELETT'");
    // Without strict mode, it replaces the old one with silence.
    assert_eq!(switch("ON_SOUND=P; ON_SOUND=X;").on_sound, None);
    assert_eq!(switch("ON_SOUND=\"?\";").on_sound.as_deref(), Some("?"));
}

#[test]
fn booleans_are_words_or_digits() {
    for (text, value) in [("TRUE", true), ("\"true\"", true), ("1", true), ("0", false)] {
        assert_eq!(sound(&format!("LOOP={text};")).looping, value, "{text}");
    }
    assert!(!sound("LOOP=TRUE; LOOP=FALSE;").looping);
    assert_eq!(sound_error("LOOP=YES;"), "Bad boolean value: YES");
}

#[test]
fn percentages_are_from_0_to_100() {
    for (text, value) in [("25%", 0.25), ("100%", 1.0), ("0.5", 0.5), ("7", 1.0), ("-1", 0.0)] {
        assert_eq!(sound(&format!("VOLUME={text};")).volume, value, "{text}");
    }
    assert_eq!(
        sound_error("VOLUME=0.5;"),
        "Bad percent value '0.5': Should be a number followed by %"
    );
    assert_eq!(
        sound_error("VOLUME=101%;"),
        "Bad percent value '101': Must be between 0% and 100%"
    );
    assert_eq!(sound_error("VOLUME=%;"), "Bad floating point value: ");
}

#[test]
fn other_numbers_can_be_any_percentage() {
    for (text, value) in
        [("1.5", 1.5), ("-3", -3.0), ("250%", 2.5), ("-5%", -5.0), ("0x1F", 31.0)]
    {
        assert_eq!(sound(&format!("MAX_DISTANCE={text};")).max_distance, value, "{text}");
    }
    assert_eq!(sound("MAX_DISTANCE=INF;").max_distance, f32::INFINITY);
    assert!(sound("MAX_DISTANCE=NAN;").max_distance.is_nan());
    assert_eq!(sound_error("MAX_DISTANCE=FAR;"), "Bad floating point value: FAR");
    assert_eq!(
        sound_error("MAX_DISTANCE=-5%;"),
        "Bad percent value '-5%': Should be a number followed by %"
    );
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
