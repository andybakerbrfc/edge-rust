//! Unit tests for `src/service/font_target.rs`.

use edge_core::domain::FontKind;
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

/// The first and last character and the name of each patch, the newest first.
fn patches(text: &str) -> Vec<(i32, i32, String)> {
    let mut definitions = load(&[(DefKind::Fonts, &format!("[A] PATCHES={text};"))]);
    let patches = definitions.fonts.remove(0).patches;
    patches.into_iter().map(|patch| (patch.first, patch.last, patch.patch)).collect()
}

#[test]
fn patches_are_for_characters_or_their_numbers() {
    assert_eq!(patches("P(\"a\" : \"z\")"), [(97, 122, "P".to_owned())]);
    assert_eq!(patches("P(33:111)"), [(33, 111, "P".to_owned())]);
    assert_eq!(patches("P(5)"), [(53, 53, "P".to_owned())]);
}

#[test]
fn a_font_can_be_an_image() {
    let definitions = load(&[(DefKind::Fonts, "[A] TYPE=IMAGE; IMAGE=\"font\";")]);
    let font = &definitions.fonts[0];
    assert!(matches!(font.kind, FontKind::Image));
    assert_eq!(font.image_name, "font");
}

#[test]
fn incomplete_fonts_are_errors() {
    assert_eq!(apply_error(DefKind::Fonts, "[A]"), "Missing font patch list.");
    let error = apply_error(DefKind::Fonts, "[A] PATCHES=P;");
    assert_eq!(error, "Malformed font patch: P");
}
