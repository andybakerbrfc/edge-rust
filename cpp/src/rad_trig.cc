//----------------------------------------------------------------------------
//  EDGE Radius Trigger / Tip Code (menus of scripts)
//----------------------------------------------------------------------------
// 
//  Copyright (c) 1999-2010  The EDGE Team.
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
// -KM- 1998/11/25 Fixed problems created by DDF.
//   Radius Triggers can be added to wad files.  RSCRIPT is the lump.
//   Tip function can handle graphics.
//   New functions: ondeath, #version
//   Radius Triggers with radius < 0 affect entire map.
//   Radius triggers used to save compatibility with hacks in Doom/Doom2 
//       (eg MAP07, E2M8, E3M8, MAP32 etc..)
//
// -AJA- 1999/10/23: Began work on a state model for RTS actions.
//
// -AJA- 1999/10/24: Split off actions into rad_act.c, and structures
//       into the rad_main.h file.
//
// -AJA- 2000/01/04: Split off parsing code into rad_pars.c.
//
// Running the scripts is in src/play/rad_trig.rs.
//

#include "i_defs.h"

#include "epi/file.h"
#include "epi/filesystem.h"

#include "dm_defs.h"
#include "dm_state.h"
#include "e_main.h"
#include "hu_draw.h"
#include "hu_style.h"
#include "hu_stuff.h"
#include "g_game.h"
#include "m_argv.h"
#include "m_misc.h"
#include "m_random.h"
#include "p_local.h"
#include "p_spec.h"
#include "rad_trig.h"
#include "rad_act.h"
#include "r_defs.h"
#include "am_map.h"
#include "r_colormap.h"
#include "r_draw.h"
#include "r_modes.h"
#include "s_sound.h"
#include "w_wad.h"
#include "z_zone.h"


class rts_menu_c
{
private:
	static const int MAX_TITLE  = 24;
	static const int MAX_CHOICE = 9;

	rad_trigger_t *trigger;

	style_c *style;

	std::string title;

	std::vector< std::string > choices;

public:
	rts_menu_c(s_show_menu_t *menu, rad_trigger_t *_trigger, style_c *_style) :
		trigger(_trigger), style(_style), title(), choices()
	{
		const char * text = menu->title;
		if (menu->use_ldf)
			text = language[text];

		title = text;

		bool no_choices = (! menu->options[0] || ! menu->options[1]);

		for (int idx = 0; (idx < 9) && menu->options[idx]; idx++)
			AddChoice(no_choices ? 0 : ('1' + idx), menu->options[idx], menu->use_ldf);
	}

	~rts_menu_c() { /* nothing to do */ }

private:
	void AddChoice(char key, const char *text, bool use_ldf)
	{
		if (use_ldf)
			text = language[text];

		std::string choice_line = text;

		if (key)
		{
			char buffer[8];
			sprintf(buffer, "%c. ", key);

			choice_line = std::string(buffer) + choice_line;
		}

		choices.push_back(choice_line);
	}

public:
	int NumChoices() const
	{
		return (int)choices.size();
	}

	void NotifyResult(int result)
	{
		trigger->menu_result = result;
	}

	void Drawer()
	{
		style->DrawBackground();

		HUD_Reset();

		HUD_SetAlignment(0, -1);
		HUD_SetTextColor(T_WHITE);  // TODO changeable

		float total_h = HUD_StringHeight(title.c_str());
		total_h += HUD_FontHeight() * (NumChoices() + 1);

		float y = 100 - total_h / 2.0f;

		HUD_DrawText(160, y, title.c_str());

		y += HUD_StringHeight(title.c_str());
		y += HUD_FontHeight();

		HUD_SetTextColor(T_LTBLUE);  // TODO changeable

		for (int c = 0; c < NumChoices(); c++, y += HUD_FontHeight())
		{
			HUD_DrawText(160, y, choices[c].c_str());
		}

		HUD_SetAlignment();
		HUD_SetTextColor();
	}

	int CheckKey(int key)
	{
		if ('a' <= key && key <= 'z')
			key = toupper(key);

		if (key == 'Q' || key == 'X')  // cancel
			return 0;

		if ('1' <= key && key <= ('0' + NumChoices()))
			return key - '0';

		if (NumChoices() < 2 &&
			(key == KEYD_SPACE || key == KEYD_ENTER || key == 'Y'))
			return 1;

		return -1;  /* invalid */
	}
};

// RTS menu active ?
bool rts_menuactive = false;
static rts_menu_c *rts_curr_menu = NULL;


void RAD_Init(void)
{
	RAD_InitTips();
}

void RAD_StartMenu(rad_trigger_t *R, s_show_menu_t *menu)
{
	SYS_ASSERT(! rts_menuactive);

	// find the right style
	styledef_c *def = NULL;

	if (R->menu_style_name)
		def = styledefs.Lookup(R->menu_style_name);

	if (! def) def = styledefs.Lookup("RTS MENU");
	if (! def) def = styledefs.Lookup("MENU");
	if (! def) def = default_style;

	rts_curr_menu = new rts_menu_c(menu, R, hu_styles.Lookup(def));
	rts_menuactive = true;
}

void RAD_FinishMenu(int result)
{
	if (! rts_menuactive)
		return;
	
	SYS_ASSERT(rts_curr_menu);

	// zero is cancelled, otherwise result is 1..N
	if (result < 0 || result > MAX(1, rts_curr_menu->NumChoices()))
		return;

	rts_curr_menu->NotifyResult(result);

	delete rts_curr_menu;

	rts_curr_menu = NULL;
	rts_menuactive = false;
}

static void RAD_MenuDrawer(void)
{
	SYS_ASSERT(rts_curr_menu);

	rts_curr_menu->Drawer();
}


void RAD_Drawer(void)
{
	if (! automapactive)
		RAD_DisplayTips();
	
	if (rts_menuactive)
		RAD_MenuDrawer();
}


bool RAD_Responder(event_t * ev)
{
	if (ev->type != ev_keydown)
		return false;

	if (! rts_menuactive)
		return false;
		
	SYS_ASSERT(rts_curr_menu);

	int check = rts_curr_menu->CheckKey(ev->value.key.sym);

	if (check >= 0)
	{
		RAD_FinishMenu(check);
		return true;
	}

	return false;
}

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
