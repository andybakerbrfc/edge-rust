//! Copies the definitions which `edge-ddf` has read into the ones which the C++ code
//! and the simulation use.
//!
//! The models name each other, and the structures of C++ have pointers to each
//! other.  So all objects are created first, and filled afterwards.
//!
//! Objects, strings and lists are created by C++ (`cpp/src/e_bridge_ddf.cc`).  They
//! are needed until the program ends, and so is everything which is allocated here
//! with `new_object`.
//!
//! This module disappears when nothing uses the structures of C++ any more.

#![allow(non_camel_case_types)]

mod maps;
mod presentation;
mod states;
mod things;

use std::collections::HashMap;
use std::ffi::{CString, c_char, c_int, c_uint};
use std::ptr::{null, null_mut};

use edge_core::domain::{Colour, Definitions, StateGroup, StateId};
use edge_parse::domain::same_name;

use crate::c_text::to_c;
use crate::play::ddf::anim::animdef_c;
use crate::play::ddf::attack::atkdef_c;
use crate::play::ddf::colormap::colourmap_c;
use crate::play::ddf::font::fontdef_c;
use crate::play::ddf::game::gamedef_c;
use crate::play::ddf::image::imagedef_c;
use crate::play::ddf::level::mapdef_c;
use crate::play::ddf::line::{linetype_c, sectortype_c};
use crate::play::ddf::playlist::pl_entry_c;
use crate::play::ddf::sfx::sfxdef_c;
use crate::play::ddf::states::state_t;
use crate::play::ddf::style::styledef_c;
use crate::play::ddf::thing::{benefit_t, mobjtype_c, pickup_effect_c};
use crate::play::ddf::weapon::weapondef_c;
use crate::play::ddf::{array_c, lumpname_c, sfx_t, strent_c, vector_t};
use crate::play::p_switch::switchdef_c;

/// `RGB_NO_VALUE`: bright CYAN
const RGB_NO_VALUE: c_uint = 0x01FEFE;

/// An animation in the intermission, which only C++ uses.
#[repr(C)]
struct wi_animdef_c {
    _private: [u8; 0],
}

/// The name of a thing, which only C++ uses.
#[repr(C)]
struct mobj_strref_c {
    _private: [u8; 0],
}

unsafe extern "C" {
    safe fn bridge_new_anim() -> *mut animdef_c;
    safe fn bridge_new_attack() -> *mut atkdef_c;
    safe fn bridge_new_colourmap() -> *mut colourmap_c;
    safe fn bridge_new_font() -> *mut fontdef_c;
    safe fn bridge_new_game_def() -> *mut gamedef_c;
    safe fn bridge_new_image() -> *mut imagedef_c;
    safe fn bridge_new_level() -> *mut mapdef_c;
    safe fn bridge_new_linetype() -> *mut linetype_c;
    safe fn bridge_new_sectortype() -> *mut sectortype_c;
    safe fn bridge_new_playlist() -> *mut pl_entry_c;
    safe fn bridge_new_sound() -> *mut sfxdef_c;
    safe fn bridge_new_style() -> *mut styledef_c;
    safe fn bridge_new_switch() -> *mut switchdef_c;
    safe fn bridge_new_thing() -> *mut mobjtype_c;
    safe fn bridge_new_weapon() -> *mut weapondef_c;
    safe fn bridge_new_attack_thing() -> *mut mobjtype_c;
    fn bridge_set_default_style(style: *mut styledef_c);

    fn bridge_set_text(text: *mut strent_c, value: *const c_char);
    fn bridge_add_text(list: *mut array_c, text: *const c_char);
    fn bridge_add_state_range(group: *mut vector_t, first: c_int, last: c_int);
    fn bridge_add_map_position(game: *mut gamedef_c, name: *const c_char, x: c_int, y: c_int);
    fn bridge_add_game_anim(game: *mut gamedef_c, level: *const c_char) -> *mut wi_animdef_c;
    fn bridge_add_game_frame(
        anim: *mut wi_animdef_c,
        pic: *const c_char,
        tics: c_int,
        x: c_int,
        y: c_int,
    );

    fn bridge_find_sound(name: *const c_char) -> *mut sfx_t;
    fn bridge_new_thing_reference(name: *const c_char) -> *mut mobj_strref_c;
    fn bridge_find_thing(name: *const c_char) -> *const mobjtype_c;

    safe fn bridge_resize_states(count: c_int) -> *mut state_t;
    fn bridge_add_sprite_name(name: *const c_char);
    fn bridge_add_model_name(name: *const c_char);

    fn bridge_set_languages(names: *const *const c_char, count: c_int);
    fn bridge_set_language_references(refs: *const *const c_char, count: c_int);
    fn bridge_set_language_texts(lang: c_int, texts: *const *const c_char, count: c_int);
}

// SAFETY, for this module and the ones in `def_export/`: the objects were created by
// C++ and are never freed.  Nothing else uses them yet, because this runs during the
// startup, on the main thread.

/// Copies all definitions.  Must be called once, after `DDF_Init` and before anything
/// uses a definition.
///
/// The result knows the objects.  Scripts need them too.
pub fn export_definitions(definitions: &Definitions) -> Exporter<'_> {
    let mut exporter = Exporter {
        definitions,
        colourmaps: create(definitions.colourmaps.len(), bridge_new_colourmap),
        fonts: create(definitions.fonts.len(), bridge_new_font),
        games: create(definitions.games.len(), bridge_new_game_def),
        attacks: create(definitions.attacks.len(), bridge_new_attack),
        weapons: create(definitions.weapons.len(), bridge_new_weapon),
        benefits: HashMap::new(),
        pickup_effects: HashMap::new(),
    };
    unsafe {
        exporter.export_languages();
        // everything else finds sounds by their names
        exporter.export_sounds();
        exporter.export_colourmaps();
        exporter.export_images();
        exporter.export_fonts();
        exporter.export_styles();
        exporter.export_things();
        exporter.export_attacks();
        exporter.export_weapons();
        exporter.export_states();
        exporter.export_playlist();
        exporter.export_lines();
        exporter.export_sectors();
        exporter.export_switches();
        exporter.export_animations();
        exporter.export_games();
        exporter.export_levels();
    }
    exporter
}

/// The objects of C++ have the same positions as the models in `definitions`.
pub struct Exporter<'a> {
    definitions: &'a Definitions,
    colourmaps: Vec<*mut colourmap_c>,
    fonts: Vec<*mut fontdef_c>,
    games: Vec<*mut gamedef_c>,
    attacks: Vec<*mut atkdef_c>,
    weapons: Vec<*mut weapondef_c>,
    /// The lists which exist already, by the number of the
    /// [`SharedList`](edge_core::domain::SharedList).
    benefits: HashMap<usize, *mut benefit_t>,
    pickup_effects: HashMap<usize, *mut pickup_effect_c>,
}

fn create<T>(count: usize, new: extern "C" fn() -> *mut T) -> Vec<*mut T> {
    (0..count).map(|_| new()).collect()
}

/// A new object which is never freed.
pub fn new_object<T>(value: T) -> *mut T {
    Box::into_raw(Box::new(value))
}

/// Finds the object of the first model with this name, as the `Lookup` functions.
fn find<M, T>(
    models: &[M],
    objects: &[*mut T],
    name: Option<&String>,
    name_of: fn(&M) -> &String,
) -> *mut T {
    let Some(name) = name.filter(|name| !name.is_empty()) else {
        return null_mut();
    };
    let position = models
        .iter()
        .position(|model| same_name(name_of(model), name));
    position.map_or(null_mut(), |i| objects[i])
}

impl Exporter<'_> {
    fn colourmap(&self, name: Option<&String>) -> *const colourmap_c {
        find(&self.definitions.colourmaps, &self.colourmaps, name, |c| {
            &c.name
        })
    }

    fn font(&self, name: Option<&String>) -> *mut fontdef_c {
        find(&self.definitions.fonts, &self.fonts, name, |f| &f.name)
    }

    fn game(&self, name: Option<&String>) -> *mut gamedef_c {
        find(&self.definitions.games, &self.games, name, |g| &g.name)
    }

    fn attack(&self, name: Option<&String>) -> *mut atkdef_c {
        find(&self.definitions.attacks, &self.attacks, name, |a| &a.name)
    }

    pub fn weapon(&self, name: Option<&String>) -> *mut weapondef_c {
        find(&self.definitions.weapons, &self.weapons, name, |w| &w.name)
    }
}

/// Makes a C string.  Each character is one byte, as in the files.
fn c_text(text: &str) -> CString {
    let bytes: Vec<u8> = text.chars().map(|c| c as u32 as u8).collect();
    to_c(&bytes)
}

/// A text which is never freed.
pub fn new_text(text: &str) -> *mut c_char {
    c_text(text).into_raw()
}

/// Leaves a string which is null as it is if the text is empty.  C++ makes no
/// difference between them.
unsafe fn set_text(field: *mut strent_c, text: &str) {
    unsafe {
        if !text.is_empty() || !(*field).data.is_null() {
            bridge_set_text(field, c_text(text).as_ptr());
        }
    }
}

/// `lumpname_c::Set`
pub fn lump(text: &str) -> lumpname_c {
    let mut name: lumpname_c = [0; 10];
    for (to, from) in name.iter_mut().zip(text.chars().take(9)) {
        *to = from as u32 as c_char;
    }
    name
}

/// Null for no sound.  Unknown names were reported when the definition was read.
pub fn sound(name: Option<&String>) -> *mut sfx_t {
    let Some(name) = name else {
        return null_mut();
    };
    unsafe { bridge_find_sound(c_text(name).as_ptr()) }
}

/// Null if the name is empty.  The name is not unknown, except in lax mode.
fn thing(name: &str) -> *const mobjtype_c {
    if name.is_empty() {
        return null();
    }
    unsafe { bridge_find_thing(c_text(name).as_ptr()) }
}

fn rgb(colour: Option<Colour>) -> c_uint {
    colour.map_or(RGB_NO_VALUE, |c| {
        c_uint::from(c.red) << 16 | c_uint::from(c.green) << 8 | c_uint::from(c.blue)
    })
}

/// The number of a state in C++, where 0 is `S_NULL`.
fn state(id: Option<StateId>) -> c_int {
    id.map_or(0, |id| id.0 as c_int + 1)
}

unsafe fn add_states(group: *mut vector_t, states: &StateGroup) {
    for &(first, last) in &states.ranges {
        unsafe { bridge_add_state_range(group, state(Some(first)), state(Some(last))) };
    }
}
