//! Unit tests for `src/domain/colour.rs`.

use edge_core::domain::Colour;
use edge_parse::domain::read_colour;

#[test]
fn colours_are_hexadecimal() {
    assert_eq!(read_colour("#1020fF"), Ok(Some(Colour::new(16, 32, 255))));
    assert_eq!(read_colour("none"), Ok(None));
    for wrong in ["", "RED", "102030", "#1020"] {
        assert_eq!(read_colour(wrong), Err(()), "{wrong}");
    }
}

#[test]
fn the_colour_which_means_none_in_cpp_is_changed() {
    assert_eq!(read_colour("#01FEFE"), Ok(Some(Colour::new(0, 255, 255))));
}
