//! Unit tests for `src/service/entry_target.rs`.

use edge_core::domain::{Animation, Definitions};
use edge_ddf::domain::DefKind;
use edge_parse::domain::Strictness;

use crate::common::{apply, apply_error};

/// Applies several files, and returns `name first last speed`.
fn animations(files: &[&str]) -> Vec<String> {
    let mut definitions = Definitions::default();
    for text in files {
        apply(DefKind::Animations, text, Strictness::Silent, &mut definitions).unwrap();
    }
    let show = |a: &Animation| format!("{} {} {} {}", a.name, a.first, a.last, a.speed);
    definitions.animations.iter().map(show).collect()
}

const FIRST_FILE: &str = "[A_1] FIRST=P; LAST=Q; SPEED=3T; [B] FIRST=R; LAST=S;";

#[test]
fn an_entry_replaces_the_old_one_in_its_place() {
    let list = animations(&[FIRST_FILE, "[A1] FIRST=X; LAST=Y;"]);
    assert_eq!(list, ["A_1 X Y 8", "B R S 8"]);
}

#[test]
fn an_extended_entry_keeps_its_other_fields() {
    let list = animations(&[FIRST_FILE, "[++A_1] FIRST=X;"]);
    assert_eq!(list, ["A_1 X Q 3", "B R S 8"]);
}

#[test]
fn clear_all_forgets_earlier_files() {
    let list = animations(&[FIRST_FILE, "#CLEARALL\n[C] FIRST=X; LAST=Y;"]);
    assert_eq!(list, ["C X Y 8"]);
}

#[test]
fn the_last_value_of_a_field_wins() {
    assert_eq!(animations(&["[A] FIRST=X,Y; LAST=Z; LAST=W;"]), ["A Y W 8"]);
}

#[test]
fn unknown_names_are_mistakes() {
    let error = |text| apply_error(DefKind::Animations, text);
    assert_eq!(error("[++A] FIRST=X;"), "Unknown animdef to extend: A");
    assert_eq!(error("[A] COLOUR=X;"), "Unknown anims.ddf command: COLOUR");
    // Without strict mode, the field is ignored.
    assert_eq!(animations(&["[A] COLOUR=X; FIRST=Y; LAST=Z;"]), ["A Y Z 8"]);
}
