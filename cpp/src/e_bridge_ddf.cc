//----------------------------------------------------------------------------
//  EDGE Bridge for the definitions
//----------------------------------------------------------------------------
//
//  Copyright (c) 1999-2009  The EDGE Team.
//
//  This program is free software; you can redistribute it and/or
//  modify it under the terms of the GNU General Public License
//  as published by the Free Software Foundation; either version 2
//  of the License, or (at your option) any later version.
//
//  This program is distributed in the hope that it will be useful,
//  but WITHOUT ANY WARRANTY; without even the implied warranty of
//  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//  GNU General Public License for more details.
//
//----------------------------------------------------------------------------
//
//  Based on the DOOM source code, released by Id Software under the
//  following copyright:
//
//    Copyright (C) 1993-1996 by id Software, Inc.
//
//----------------------------------------------------------------------------
//
//  Rust reads DDF (src/w_ddf.rs) and fills the definitions which C++ uses
//  (src/def_export.rs).  These functions create the objects, because the
//  lists and the strings in them belong to C++ classes.
//

#include "i_defs.h"

#include "ddf/main.h"
#include "ddf/anim.h"
#include "ddf/attack.h"
#include "ddf/colormap.h"
#include "ddf/font.h"
#include "ddf/game.h"
#include "ddf/image.h"
#include "ddf/language.h"
#include "ddf/level.h"
#include "ddf/line.h"
#include "ddf/playlist.h"
#include "ddf/sfx.h"
#include "ddf/states.h"
#include "ddf/style.h"
#include "ddf/switch.h"
#include "ddf/thing.h"
#include "ddf/weapon.h"

#include "e_main.h"
#include "z_zone.h"

// Creates an object with default values at the end of its list
#define NEW_DEFINITION(name, type, list)  \
	type *name(void)  \
	{  \
		type *def = new type;  \
		list.Insert(def);  \
		return def;  \
	}

extern "C" {

NEW_DEFINITION(bridge_new_anim,       animdef_c,    animdefs)
NEW_DEFINITION(bridge_new_attack,     atkdef_c,     atkdefs)
NEW_DEFINITION(bridge_new_colourmap,  colourmap_c,  colourmaps)
NEW_DEFINITION(bridge_new_font,       fontdef_c,    fontdefs)
NEW_DEFINITION(bridge_new_game_def,   gamedef_c,    gamedefs)
NEW_DEFINITION(bridge_new_image,      imagedef_c,   imagedefs)
NEW_DEFINITION(bridge_new_level,      mapdef_c,     mapdefs)
NEW_DEFINITION(bridge_new_linetype,   linetype_c,   linetypes)
NEW_DEFINITION(bridge_new_sectortype, sectortype_c, sectortypes)
NEW_DEFINITION(bridge_new_playlist,   pl_entry_c,   playlist)
NEW_DEFINITION(bridge_new_sound,      sfxdef_c,     sfxdefs)
NEW_DEFINITION(bridge_new_style,      styledef_c,   styledefs)
NEW_DEFINITION(bridge_new_switch,     switchdef_c,  switchdefs)
NEW_DEFINITION(bridge_new_thing,      mobjtype_c,   mobjtypes)
NEW_DEFINITION(bridge_new_weapon,     weapondef_c,  weapondefs)

// The thing of an attack is not in the list
mobjtype_c *bridge_new_attack_thing(void)
{
	return new mobjtype_c;
}

void bridge_set_default_style(styledef_c *style)
{
	default_style = style;
}

// ---- parts of definitions ----

void bridge_set_text(epi::strent_c *text, const char *value)
{
	text->Set(value);
}

void bridge_add_text(epi::strlist_c *list, const char *text)
{
	list->Insert(text);
}

void bridge_add_state_range(state_group_t *group, int first, int last)
{
	state_range_t range;

	range.first = first;
	range.last  = last;

	group->push_back(range);
}

void bridge_add_map_position(gamedef_c *game, const char *name, int x, int y)
{
	wi_mapposdef_c *pos = new wi_mapposdef_c;

	pos->name.Set(name);
	pos->x = x;
	pos->y = y;

	game->mappos.Insert(pos);
}

// A level of NULL means that the animation is shown for all levels
wi_animdef_c *bridge_add_game_anim(gamedef_c *game, const char *level)
{
	wi_animdef_c *anim = new wi_animdef_c;

	if (level)
	{
		anim->type = wi_animdef_c::WI_LEVEL;
		anim->level.Set(level);
	}

	game->anims.Insert(anim);
	return anim;
}

void bridge_add_game_frame(wi_animdef_c *anim, const char *pic, int tics, int x, int y)
{
	wi_framedef_c *frame = new wi_framedef_c;

	frame->pic.Set(pic);
	frame->tics = tics;
	frame->x = x;
	frame->y = y;

	anim->frames.Insert(frame);
}

// ---- references ----

// Returns NULL if there is no such sound
sfx_t *bridge_find_sound(const char *name)
{
	return sfxdefs.GetEffect(name, false);
}

mobj_strref_c *bridge_new_thing_reference(const char *name)
{
	return new mobj_strref_c(name);
}

// In lax mode, this is the default thing if the name is unknown
const mobjtype_c *bridge_find_thing(const char *name)
{
	return mobjtypes.Lookup(name);
}

// ---- states ----

// The new states have no contents yet
state_t *bridge_resize_states(int count)
{
	Z_Resize(states, state_t, count);

	num_states = count;
	return states;
}

void bridge_add_sprite_name(const char *name)
{
	ddf_sprite_names.push_back(std::string(name));
}

void bridge_add_model_name(const char *name)
{
	ddf_model_names.push_back(std::string(name));
}

// ---- languages ----

static void MakeList(epi::strlist_c& list, const char *const *texts, int count)
{
	for (int i = 0; i < count; i++)
		list.Insert(texts[i]);
}

void bridge_set_languages(const char *const *names, int count)
{
	epi::strlist_c list;
	MakeList(list, names, count);

	language.LoadLanguageChoices(list);
}

void bridge_set_language_references(const char *const *refs, int count)
{
	epi::strlist_c list;
	MakeList(list, refs, count);

	language.LoadLanguageReferences(list);
}

// There is one text for each reference, or NULL
void bridge_set_language_texts(int lang, const char *const *texts, int count)
{
	epi::strlist_c list;
	MakeList(list, texts, count);

	language.LoadLanguageValues(lang, list);
}

// ---- progress ----

void bridge_local_progress(int step, int total)
{
	E_LocalProgress(step, total);
}

} // extern "C"

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
