use crate::domain::Colour;
use crate::domain::flag_set::flag_set;

/// A change of all colours, such as the red screen after damage
/// (`colourmap_c`).
///
/// -AJA- 1999/07/09: colmap.ddf structures.
///
/// The C++ version also contains data of the renderer: the colour of fonts, a
/// cache and an analysis.  They are not part of the definition.
#[derive(Clone, Debug, PartialEq)]
pub struct Colourmap {
    pub name: String,
    /// Empty if there is only a colour.
    pub lump_name: String,
    /// The first of the maps in the lump.
    pub start: i32,
    pub length: i32,
    pub special: ColourmapSpecial,
    /// colours for GL renderer
    pub gl_colour: Option<Colour>,
}

flag_set! {
    /// `colourspecial_e`
    ColourmapSpecial {
        /// don't apply gun-flash type effects (looks silly for fog)
        NO_FLASH = 0x0001;
        /// for fonts, apply the FONTWHITEN mapping first
        WHITEN = 0x0002;
    }
}

impl Colourmap {
    /// A colourmap with the default values (`colourmap_c::Default`).  They depend
    /// on the name.
    pub fn new(name: String) -> Colourmap {
        // make sure fonts get whitened properly (as the default)
        let is_text = name.get(..4).is_some_and(|start| start.eq_ignore_ascii_case("TEXT"));
        Colourmap {
            name,
            lump_name: String::new(),
            start: 0,
            length: 0,
            special: if is_text { ColourmapSpecial::WHITEN } else { ColourmapSpecial::NONE },
            gl_colour: None,
        }
    }
}
