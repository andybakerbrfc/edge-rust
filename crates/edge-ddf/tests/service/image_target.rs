//! Unit tests for `src/service/image_target.rs`.

use edge_core::domain::{BuiltinImage, Colour, Image, ImageFormat, ImageKind, ImageNamespace};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

fn image(text: &str) -> Image {
    load(&[(DefKind::Images, text)]).images.remove(0)
}

#[test]
fn the_name_contains_the_namespace() {
    let image = image("[tex:A] IMAGE_DATA=LUMP:PNG:FOO;");
    assert!(matches!(image.namespace, ImageNamespace::Texture));
    assert_eq!(image.name, "A");
}

#[test]
fn the_data_are_a_colour_or_builtin_or_from_elsewhere() {
    let colour = image("[gfx:A] IMAGE_DATA=COLOUR:#010203;");
    assert!(matches!(colour.kind, ImageKind::Colour));
    assert_eq!(colour.colour, Some(Colour::new(1, 2, 3)));

    let builtin = image("[gfx:A] IMAGE_DATA=BUILTIN:SHADOW;");
    assert!(matches!(builtin.builtin, BuiltinImage::Shadow));

    let file = image("[gfx:A] IMAGE_DATA=FILE:\"a.jpg\";");
    assert!(matches!(file.format, ImageFormat::Jpeg));
    assert_eq!(file.info, "a.jpg");
}

#[test]
fn an_image_needs_a_known_namespace() {
    let error = apply_error(DefKind::Images, "[bad:A] IMAGE_DATA=COLOUR:#010203;");
    assert_eq!(error, "Invalid image prefix 'BAD' (use: gfx,tex,flat,spr)");
}
