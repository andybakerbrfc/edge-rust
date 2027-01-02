/// A colour with 8 bits for each part (`rgbcol_t`).
///
/// Where C++ uses `RGB_NO_VALUE`, the models have an `Option<Colour>`.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Colour {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
}

impl Colour {
    pub const BLACK: Colour = Colour::new(0, 0, 0);
    pub const WHITE: Colour = Colour::new(255, 255, 255);

    /// `RGB_MAKE`
    pub const fn new(red: u8, green: u8, blue: u8) -> Colour {
        Colour { red, green, blue }
    }
}
