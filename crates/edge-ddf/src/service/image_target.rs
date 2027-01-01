use edge_core::domain::{
    BuiltinImage, Definitions, FixTransparency, Image, ImageFormat, ImageKind, ImageNamespace,
    ImageSpecial,
};
use edge_parse::domain::{SourceProblem, find_choice, same_name};
use log::warn;

use crate::service::entry_target::{EntryTarget, match_field};
use crate::service::value_reader::ValueReader;

/// `GetImageNamespace`
const NAMESPACES: &[(&str, ImageNamespace)] = &[
    ("gfx", ImageNamespace::Graphic),
    ("tex", ImageNamespace::Texture),
    ("flat", ImageNamespace::Flat),
    ("spr", ImageNamespace::Sprite),
];

const FORMATS: &[(&str, ImageFormat)] = &[
    ("PNG", ImageFormat::Png),
    ("JPG", ImageFormat::Jpeg),
    ("JPEG", ImageFormat::Jpeg),
    ("TGA", ImageFormat::Tga),
];

/// `image_specials`
const SPECIALS: &[(&str, ImageSpecial)] = &[
    ("NOALPHA", ImageSpecial::NO_ALPHA),
    ("FORCE_MIP", ImageSpecial::MIP),
    ("FORCE_NOMIP", ImageSpecial::NO_MIP),
    ("FORCE_CLAMP", ImageSpecial::CLAMP),
    ("FORCE_SMOOTH", ImageSpecial::SMOOTH),
    ("FORCE_NOSMOOTH", ImageSpecial::NO_SMOOTH),
    ("CROSSHAIR", ImageSpecial::CROSSHAIR),
];

impl EntryTarget for Image {
    const FILE: &str = "images.ddf";
    const LABEL: &str = "image";
    const UNKNOWN_FIELD_IS_ERROR: bool = true;

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<Image> {
        &mut definitions.images
    }

    /// The name has a prefix: `gfx:TITLEPIC`.
    fn with_name(name: &str, reader: &ValueReader) -> Result<Image, SourceProblem> {
        if name.is_empty() {
            return Err(reader.problem("New image entry is missing a name!"));
        }
        let Some((prefix, name)) = name.split_once(':').filter(|(prefix, _)| !prefix.is_empty())
        else {
            return Err(reader.problem("Missing image prefix."));
        };
        let Some(namespace) = find_choice(prefix, NAMESPACES) else {
            let message = format!("Invalid image prefix '{prefix}' (use: gfx,tex,flat,spr)");
            return Err(reader.problem(message));
        };
        if name.is_empty() {
            return Err(reader.problem("Missing image name."));
        }
        // W_Image code has limited space for the name
        if name.chars().count() > 15 {
            return Err(reader.problem(format!("Image name [{name}] too long.")));
        }
        Ok(Image::new(name.to_owned(), namespace))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Image], new: &Image) -> Option<usize> {
        models.iter().position(|model| {
            same_name(&model.name, &new.name) && model.namespace == new.namespace
        })
    }

    fn reset(&mut self, new: Image) {
        *self = Image { name: std::mem::take(&mut self.name), ..new };
    }

    /// Images are never forgotten.
    fn clear_all(_images: &mut Vec<Image>) {
        warn!("Ignoring #CLEARALL in images.ddf");
    }

    fn set(
        &mut self,
        _notes: &mut (),
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        match_field!(field, {
            "IMAGE_DATA" => set_data(self, value, reader)?,
            // `DDF_ImageGetSpecial`
            "SPECIAL" => match find_choice(value, SPECIALS) {
                Some(flag) => self.special.set(flag, true),
                None => reader.tolerate(format!("Unknown image special: {value}"))?,
            },
            "X_OFFSET" => reader.read_integer(value, &mut self.x_offset)?,
            "Y_OFFSET" => reader.read_integer(value, &mut self.y_offset)?,
            "SCALE" => self.scale = reader.float(value)?,
            "ASPECT" => self.aspect = reader.float(value)?,
            // `DDF_ImageGetFixTrans`
            "FIX_TRANS" => {
                let choices =
                    [("NONE", FixTransparency::None), ("BLACKEN", FixTransparency::Blacken)];
                self.fix_trans = find_choice(value, &choices)
                    .ok_or_else(|| reader.problem(format!("Unknown FIX_TRANS type: {value}")))?;
            },
        })
    }

    fn finish(&mut self, _notes: &mut (), reader: &ValueReader) -> Result<(), SourceProblem> {
        if self.kind == ImageKind::File {
            // determine format
            self.format = find_choice(extension(&self.info), FORMATS).ok_or_else(|| {
                reader.problem(format!("Unknown image extension for '{}'", self.info))
            })?;
        }
        // TODO: check more stuff...
        Ok(())
    }
}

/// The text after the last dot of a file name, or an empty one
/// (`epi::PATH_GetExtension`).
fn extension(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    // handle filenames that being with a dot
    // (un*x style hidden files)
    match file.rsplit_once('.') {
        Some((name, extension)) if !name.is_empty() => extension,
        _ => "",
    }
}

/// `keyword:rest`, where both parts are needed.
fn split_keyword(text: &str) -> Option<(&str, &str)> {
    text.split_once(':').filter(|(keyword, rest)| {
        (1..16).contains(&keyword.chars().count()) && !rest.is_empty()
    })
}

/// `COLOUR:#rrggbb`, `BUILTIN:kind`, `FILE:name` or `LUMP:format:name`
/// (`DDF_ImageGetType`).
fn set_data(image: &mut Image, text: &str, reader: &ValueReader) -> Result<(), SourceProblem> {
    let Some((keyword, rest)) = split_keyword(text) else {
        return Err(reader.problem(format!("Malformed image type spec: {text}")));
    };
    if same_name(keyword, "COLOUR") {
        image.kind = ImageKind::Colour;
        image.colour = reader.colour(rest)?;
    } else if same_name(keyword, "BUILTIN") {
        image.kind = ImageKind::Builtin;
        let kinds = [
            ("LINEAR", BuiltinImage::Linear),
            ("QUADRATIC", BuiltinImage::Quadratic),
            ("SHADOW", BuiltinImage::Shadow),
        ];
        image.builtin = find_choice(rest, &kinds)
            .ok_or_else(|| reader.problem(format!("Unknown image BUILTIN kind: {rest}")))?;
    } else if same_name(keyword, "FILE") {
        image.kind = ImageKind::File;
        // ouch, hard work here...
        image.info = rest.to_owned();
    } else if same_name(keyword, "LUMP") {
        image.kind = ImageKind::Lump;
        let Some((format, lump)) = split_keyword(rest) else {
            return Err(reader.problem(format!("Malformed image lump spec: 'LUMP:{rest}'")));
        };
        // store the lump name
        image.info = lump.to_owned();
        image.format = find_choice(format, FORMATS).ok_or_else(|| {
            reader.problem(format!("Unknown image format: {format} (use PNG or JPEG)"))
        })?;
    } else {
        return Err(reader.problem(format!("Unknown image type: {keyword}")));
    }
    Ok(())
}
