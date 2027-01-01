//! Unit tests for `src/service/colourmap_target.rs`.

use edge_core::domain::{Colour, ColourmapSpecial};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

#[test]
fn a_colourmap_has_a_lump_or_a_colour() {
    let text = "[A] LUMP=X; START=3; LENGTH=5; SPECIAL=NO_FLASH,WHITEN; [B] GL_COLOUR=#102030;";
    let definitions = load(&[(DefKind::Colourmaps, text)]);
    let [first, second] = definitions.colourmaps.as_slice() else { panic!() };
    assert_eq!((first.lump_name.as_str(), first.start, first.length), ("X", 3, 5));
    assert_eq!(first.special, ColourmapSpecial::NO_FLASH.and(ColourmapSpecial::WHITEN));
    assert_eq!(second.gl_colour, Some(Colour::new(16, 32, 48)));
    let error = apply_error(DefKind::Colourmaps, "[A]");
    assert_eq!(error, "Colourmap entry missing LUMP or GL_COLOUR.");
}

#[test]
fn the_length_must_be_positive() {
    let error = apply_error(DefKind::Colourmaps, "[A] LUMP=X; LENGTH=0;");
    assert_eq!(error, "Bad LENGTH value for colmap: 0");
}
