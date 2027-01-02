use crate::domain::Colour;
use crate::domain::flag_set::flag_set;

/// An image which replaces or adds to those in the WAD files (`imagedef_c`).
///
/// -AJA- 2004/11/16 Images.ddf
#[derive(Clone, Debug, PartialEq)]
pub struct Image {
    pub name: String,
    /// Images of different namespaces can have the same name.
    pub namespace: ImageNamespace,
    pub kind: ImageKind,
    /// IMGDT_Colour
    pub colour: Option<Colour>,
    /// IMGDT_Builtin
    pub builtin: BuiltinImage,
    /// IMGDT_WadXXX, IMGDT_Package, IMGDT_File, IMGDT_Lump
    pub info: String,
    /// IMGDT_Lump, IMGDT_File (etc)
    pub format: ImageFormat,
    pub special: ImageSpecial,
    pub x_offset: i32,
    pub y_offset: i32,
    pub fix_trans: FixTransparency,
    // COMPOSE specifics:
    //   rgbcol_t base_col;
    //   percent_t base_trans;
    //   compose_overlay_t *overlays;
    //
    // WAD specifics:
    //   lumpname_c palette;
    //   colourmap_c *colmap;
    //
    // CONVERSION
    //   float gamma;
    //   h_formula_t   conv_h;
    //   rgb_formula_t conv_s, conv_v;
    //   rgb_formula_t conv_r, conv_g, conv_b, conv_a;
    //
    // RENDERING specifics:
    pub scale: f32,
    pub aspect: f32,
    //   percent_t translucency;
    //   angle_t rotation;
}

/// `image_namespace_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageNamespace {
    Graphic,
    Texture,
    Flat,
    Sprite,
}

/// `imagedata_type_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageKind {
    /// solid colour
    Colour,
    /// built-in pre-fab DYI kit
    Builtin,
    /// load from an image file
    File,
    /// load from lump in a WAD
    Lump,
    // future:
    // IMGDT_WadFlat
    // IMGDT_WadTex
    // IMGDT_WadGfx
    // IMGDT_WadSprite
    // IMGDT_WadPlaySkin
    // IMGDT_WadTexPatch
    //
    // IMGDT_Package
    // IMGDT_Composed
}

/// `builtin_image_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuiltinImage {
    Quadratic,
    Linear,
    Shadow,
}

/// `L_image_format_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Tga,
}

/// `image_fix_trans_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FixTransparency {
    /// no modification (the default)
    None,
    /// make 100% transparent pixels Black
    Blacken,
}

flag_set! {
    /// `image_special_e`
    ImageSpecial {
        /// image does not require an alpha channel
        NO_ALPHA = 0x0001;
        /// force   mip-mapping
        MIP = 0x0002;
        /// disable mip-mapping
        NO_MIP = 0x0004;
        /// clamp image
        CLAMP = 0x0008;
        /// force smoothing
        SMOOTH = 0x0010;
        /// disable smoothing
        NO_SMOOTH = 0x0020;
        /// weapon crosshair (center vertically)
        CROSSHAIR = 0x0040;
    }
}

impl Image {
    /// An image with the default values (`imagedef_c::Default`).
    pub fn new(name: String, namespace: ImageNamespace) -> Image {
        Image {
            name,
            namespace,
            kind: ImageKind::Colour,
            colour: Some(Colour::BLACK),
            builtin: BuiltinImage::Quadratic,
            info: String::new(),
            format: ImageFormat::Png,
            special: ImageSpecial::NONE,
            x_offset: 0,
            y_offset: 0,
            fix_trans: FixTransparency::None,
            scale: 1.0,
            aspect: 1.0,
        }
    }
}
