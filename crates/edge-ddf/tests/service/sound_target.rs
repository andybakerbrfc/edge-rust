//! Unit tests for `src/service/sound_target.rs`.

use edge_core::domain::{Definitions, Sound};
use edge_ddf::domain::DefKind;
use edge_parse::domain::Strictness;

use crate::common::{apply, apply_error};

fn sounds(files: &[&str]) -> Vec<Sound> {
    let mut definitions = Definitions::default();
    for text in files {
        apply(DefKind::Sounds, text, Strictness::Strict, &mut definitions).unwrap();
    }
    definitions.sounds
}

fn error(text: &str) -> String {
    apply_error(DefKind::Sounds, text)
}

#[test]
fn all_fields_are_used() {
    let list = sounds(&["[A] LUMP_NAME=DSA; FILE_NAME=\"a.ogg\"; SINGULAR=2; PRIORITY=64;
        VOLUME=50%; LOOP=TRUE; PRECIOUS=TRUE; MAX_DISTANCE=1500;"]);
    assert_eq!(list, [Sound {
        name: "A".to_owned(),
        lump_name: "DSA".to_owned(),
        file_name: "a.ogg".to_owned(),
        singularity: 2,
        priority: 64,
        volume: 0.5,
        looping: true,
        precious: true,
        max_distance: 1500.0,
    }]);
}

#[test]
fn old_fields_are_ignored() {
    let list = sounds(&["[A] LUMP_NAME=DSA; BITS=X; STEREO=Y;"]);
    assert_eq!(list, [Sound { lump_name: "DSA".to_owned(), ..Sound::new("A".to_owned()) }]);
}

#[test]
fn clear_all_forgets_no_sounds() {
    let list = sounds(&["[A] LUMP_NAME=DSA;", "#CLEARALL\n[B] LUMP_NAME=DSB;"]);
    let names: Vec<&str> = list.iter().map(|sound| sound.name.as_str()).collect();
    assert_eq!(names, ["A", "B"]);
}

#[test]
fn a_sound_needs_a_name_and_a_lump_or_file() {
    assert_eq!(error("[]"), "New sound entry is missing a name!");
    assert_eq!(error("[A] PRIORITY=1;"), "Missing LUMP_NAME or FILE_NAME for sound.");
    assert_eq!(sounds(&["[A] FILE_NAME=\"a.wav\";"])[0].file_name, "a.wav");
}
