use edge_core::domain::Colour;

use crate::domain::{Scanner, same_name};

/// `#RRGGBB`, or `None` for `NONE` (`DDF_MainGetRGB`).  Anything else is an error.
pub fn read_colour(text: &str) -> Result<Option<Colour>, ()> {
    if same_name(text, "NONE") {
        return Ok(None);
    }
    let mut scanner = Scanner::new(text);
    scanner.character('#');
    let parts = [(); 3].map(|()| scanner.hexadecimal(2));
    let [Some(red), Some(green), Some(blue)] = parts else {
        return Err(());
    };
    // The engine only uses the lowest 24 bits.
    let [_, red, green, blue] = (red << 16 | green << 8 | blue).to_be_bytes();
    // silently change if matches the "none specified" value
    Ok(Some(match Colour::new(red, green, blue) {
        Colour { red: 0x01, green: 0xFE, blue: 0xFE } => Colour::new(0x00, 0xFF, 0xFF),
        colour => colour,
    }))
}
