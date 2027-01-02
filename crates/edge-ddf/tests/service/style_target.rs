//! Unit tests for `src/service/style_target.rs`.

use edge_core::domain::{Colour, StyleSpecial};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

#[test]
fn groups_have_their_own_fields() {
    let definitions = load(&[
        (DefKind::Colourmaps, "[RED] LUMP=X; LENGTH=1;"),
        (DefKind::Fonts, "[F] TYPE=IMAGE;"),
        (
            DefKind::Styles,
            "[A] BACKGROUND.COLOUR=#FF0000; TEXT.COLOURMAP=RED; TEXT.FONT=F;
            TITLE.SCALE=2; SOUND.BEGIN=P; SPECIAL=TILED;",
        ),
    ]);
    let style = &definitions.styles[0];
    assert_eq!(style.background.colour, Some(Colour::new(255, 0, 0)));
    assert_eq!(style.text.colourmap.as_deref(), Some("RED"));
    assert_eq!(style.text.font.as_deref(), Some("F"));
    assert_eq!((style.text.scale, style.title.scale), (1.0, 2.0));
    assert_eq!(style.sounds.begin.as_deref(), Some("P"));
    assert!(style.special.contains(StyleSpecial::TILED));
}

#[test]
fn unknown_references_are_errors() {
    let error = apply_error(DefKind::Styles, "[A] TEXT.FONT=F;");
    assert_eq!(error, "Unknown font: F");
    let error = apply_error(DefKind::Styles, "[A] BACKGROUND=X;");
    assert_eq!(error, "Unknown styles.ddf command: BACKGROUND");
}
