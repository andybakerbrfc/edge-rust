//! Languages, and the definitions of what is seen and heard.

use std::ffi::{CString, c_char, c_int};
use std::ptr::null;

use edge_core::domain::{FontKind, TextStyle};
use edge_parse::domain::same_name;

use super::{
    Exporter, bridge_add_text, bridge_new_anim, bridge_new_image, bridge_new_playlist,
    bridge_new_sound, bridge_new_style, bridge_new_switch, bridge_set_default_style,
    bridge_set_language_references, bridge_set_language_texts, bridge_set_languages, c_text, lump,
    new_object, new_text, rgb, set_text, sound,
};
use crate::play::ddf::font::fontpatch_c;
use crate::play::ddf::strent_c;
use crate::play::ddf::style::textstyle_c;

impl Exporter<'_> {
    /// `DDF_LanguageCleanUp`
    pub(super) unsafe fn export_languages(&self) {
        let languages = &self.definitions.languages;
        let names = c_list(languages.names().iter().map(|name| Some(name.as_str())));
        let references = languages.references();
        let c_references = c_list(references.iter().copied().map(Some));
        unsafe {
            // Load the choice of languages
            bridge_set_languages(pointers(&names).as_ptr(), names.len() as c_int);
            // Load the reference table
            let count = c_references.len() as c_int;
            bridge_set_language_references(pointers(&c_references).as_ptr(), count);
            // Load the value table for each one of the languages
            for language in 0..names.len() {
                let texts = references
                    .iter()
                    .map(|text| languages.own_text(language, text));
                let texts = c_list(texts);
                let pointers = pointers(&texts);
                bridge_set_language_texts(language as c_int, pointers.as_ptr(), count);
            }
        }
    }

    pub(super) unsafe fn export_sounds(&self) {
        for (i, model) in self.definitions.sounds.iter().enumerate() {
            let def = bridge_new_sound();
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                (*def).lump_name = lump(&model.lump_name);
                set_text(&raw mut (*def).file_name, &model.file_name);
                (*def).normal.num = 1;
                (*def).normal.sounds[0] = i as c_int;
                (*def).singularity = model.singularity;
                (*def).priority = model.priority;
                (*def).volume = model.volume;
                (*def).looping = model.looping;
                (*def).precious = model.precious;
                (*def).max_distance = model.max_distance;
            }
        }
    }

    pub(super) unsafe fn export_colourmaps(&self) {
        for (model, &def) in self.definitions.colourmaps.iter().zip(&self.colourmaps) {
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                (*def).lump_name = lump(&model.lump_name);
                (*def).start = model.start;
                (*def).length = model.length;
                (*def).special = model.special.bits() as c_int;
                (*def).gl_colour = rgb(model.gl_colour);
            }
        }
    }

    pub(super) unsafe fn export_images(&self) {
        for model in &self.definitions.images {
            let def = bridge_new_image();
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                (*def).belong = model.namespace as c_int;
                (*def).r#type = model.kind as c_int;
                (*def).colour = rgb(model.colour);
                (*def).builtin = model.builtin as c_int;
                set_text(&raw mut (*def).info, &model.info);
                (*def).format = model.format as c_int;
                (*def).special = model.special.bits() as c_int;
                (*def).x_offset = model.x_offset;
                (*def).y_offset = model.y_offset;
                (*def).fix_trans = model.fix_trans as c_int;
                (*def).scale = model.scale;
                (*def).aspect = model.aspect;
            }
        }
    }

    pub(super) unsafe fn export_fonts(&self) {
        for (model, &def) in self.definitions.fonts.iter().zip(&self.fonts) {
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                // FNTYP_Patch is 1
                (*def).r#type = match model.kind {
                    FontKind::Patch => 1,
                    FontKind::Image => 2,
                };
                for patch in model.patches.iter().rev() {
                    (*def).patches = new_object(fontpatch_c {
                        next: (*def).patches,
                        char1: patch.first,
                        char2: patch.last,
                        patch1: strent_c {
                            data: new_text(&patch.patch),
                        },
                    });
                }
                set_text(&raw mut (*def).missing_patch, &model.missing_patch);
                set_text(&raw mut (*def).image_name, &model.image_name);
            }
        }
    }

    pub(super) unsafe fn export_styles(&self) {
        for model in &self.definitions.styles {
            let def = bridge_new_style();
            unsafe {
                set_text(&raw mut (*def).name, &model.name);

                let bg = &raw mut (*def).bg;
                (*bg).colour = rgb(model.background.colour);
                (*bg).translucency = model.background.translucency;
                set_text(&raw mut (*bg).image_name, &model.background.image_name);
                (*bg).scale = model.background.scale;
                (*bg).aspect = model.background.aspect;

                // T_TEXT, T_ALT, T_TITLE and T_HELP
                let texts = [&model.text, &model.alternative, &model.title, &model.help];
                (*def).text = texts.map(|text| self.text_style(text));

                let sounds = &raw mut (*def).sounds;
                (*sounds).begin = sound(model.sounds.begin.as_ref());
                (*sounds).end = sound(model.sounds.end.as_ref());
                (*sounds).select = sound(model.sounds.select.as_ref());
                (*sounds).back = sound(model.sounds.back.as_ref());
                (*sounds).error = sound(model.sounds.error.as_ref());
                (*sounds).r#move = sound(model.sounds.move_.as_ref());
                (*sounds).slider = sound(model.sounds.slider.as_ref());

                (*def).special = model.special.bits() as c_int;

                // the last one is used, see `DDF_StyleCleanUp`
                if same_name(&model.name, "DEFAULT") {
                    bridge_set_default_style(def);
                }
            }
        }
    }

    fn text_style(&self, model: &TextStyle) -> textstyle_c {
        textstyle_c {
            colmap: self.colourmap(model.colourmap.as_ref()),
            translucency: model.translucency,
            font: self.font(model.font.as_ref()),
            scale: model.scale,
            aspect: model.aspect,
        }
    }

    pub(super) unsafe fn export_playlist(&self) {
        for model in &self.definitions.playlist {
            let def = bridge_new_playlist();
            unsafe {
                (*def).number = model.number;
                (*def).r#type = model.format as c_int;
                (*def).infotype = model.source as c_int;
                set_text(&raw mut (*def).info, &model.info);
            }
        }
    }

    pub(super) unsafe fn export_switches(&self) {
        for model in &self.definitions.switches {
            let def = bridge_new_switch();
            unsafe {
                set_text((&raw mut (*def).name).cast(), &model.name);
                (*def).on_name = lump(&model.on_texture);
                (*def).off_name = lump(&model.off_texture);
                (*def).on_sfx = sound(model.on_sound.as_ref());
                (*def).off_sfx = sound(model.off_sound.as_ref());
                (*def).time = model.time;
            }
        }
    }

    pub(super) unsafe fn export_animations(&self) {
        for model in &self.definitions.animations {
            let def = bridge_new_anim();
            unsafe {
                set_text(&raw mut (*def).name, &model.name);
                (*def).r#type = model.kind as c_int;
                for pic in &model.sequence {
                    bridge_add_text(&raw mut (*def).pics, c_text(pic).as_ptr());
                }
                (*def).startname = lump(&model.first);
                (*def).endname = lump(&model.last);
                (*def).speed = model.speed;
            }
        }
    }
}

fn c_list<'a>(texts: impl Iterator<Item = Option<&'a str>>) -> Vec<Option<CString>> {
    texts.map(|text| text.map(c_text)).collect()
}

/// Null for texts which do not exist.
fn pointers(texts: &[Option<CString>]) -> Vec<*const c_char> {
    texts
        .iter()
        .map(|text| text.as_ref().map_or(null(), |text| text.as_ptr()))
        .collect()
}
