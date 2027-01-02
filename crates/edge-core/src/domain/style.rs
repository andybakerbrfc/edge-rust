use crate::domain::Colour;
use crate::domain::flag_set::flag_set;

/// The appearance and the sounds of a menu (`styledef_c`).
///
/// -AJA- 2004/11/14 Styles.ddf
#[derive(Clone, Debug, PartialEq)]
pub struct Style {
    pub name: String,
    pub background: BackgroundStyle,
    // the four text styles
    /// main text style
    pub text: TextStyle,
    /// alternative text style
    pub alternative: TextStyle,
    /// title style
    pub title: TextStyle,
    /// for help messages
    pub help: TextStyle,
    pub sounds: SoundStyle,
    pub special: StyleSpecial,
}

/// `backgroundstyle_c`
#[derive(Clone, Debug, PartialEq)]
pub struct BackgroundStyle {
    pub colour: Option<Colour>,
    pub translucency: f32,
    pub image_name: String,
    pub scale: f32,
    pub aspect: f32,
}

/// `textstyle_c`
#[derive(Clone, Debug, PartialEq)]
pub struct TextStyle {
    /// The name of a colourmap.
    pub colourmap: Option<String>,
    pub translucency: f32,
    /// The name of a font.
    pub font: Option<String>,
    pub scale: f32,
    pub aspect: f32,
    // FIXME: horizontal and vertical alignment
}

/// The names of the sounds of a menu (`soundstyle_c`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SoundStyle {
    pub begin: Option<String>,
    pub end: Option<String>,
    pub select: Option<String>,
    pub back: Option<String>,
    pub error: Option<String>,
    pub move_: Option<String>,
    pub slider: Option<String>,
}

flag_set! {
    /// `style_special_e`
    StyleSpecial {
        /// bg image should tile (otherwise covers whole area)
        TILED = 0x0001;
        /// bg image should tile (1:1 pixels)
        TILED_NO_SCALE = 0x0002;
    }
}

impl Style {
    /// A style with the default values (`styledef_c::Default`).
    pub fn new(name: String) -> Style {
        Style {
            name,
            background: BackgroundStyle::default(),
            text: TextStyle::default(),
            alternative: TextStyle::default(),
            title: TextStyle::default(),
            help: TextStyle::default(),
            sounds: SoundStyle::default(),
            special: StyleSpecial::NONE,
        }
    }
}

impl Default for BackgroundStyle {
    fn default() -> BackgroundStyle {
        BackgroundStyle {
            colour: None,
            translucency: 1.0,
            image_name: String::new(),
            scale: 1.0,
            aspect: 1.0,
        }
    }
}

impl Default for TextStyle {
    fn default() -> TextStyle {
        TextStyle { colourmap: None, translucency: 1.0, font: None, scale: 1.0, aspect: 1.0 }
    }
}
