//----------------------------------------------------------------------------
//  EDGE Radius Trigger Actions (tips and menus)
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
// -AJA- 1999/10/24: Split these off from the rad_trig.c file.
//
// The other actions are in src/play/rad_act.rs.
//

#include "i_defs.h"

#include <limits.h>

#include "dm_defs.h"
#include "dm_state.h"
#include "con_main.h"
#include "hu_draw.h"
#include "hu_stuff.h"
#include "g_game.h"
#include "m_argv.h"
#include "m_menu.h"
#include "m_random.h"
#include "p_local.h"
#include "p_spec.h"
#include "rad_trig.h"
#include "rad_act.h"
#include "r_defs.h"
#include "r_sky.h"
#include "s_sound.h"
#include "s_music.h"
#include "sv_chunk.h"
#include "r_draw.h"
#include "r_colormap.h"
#include "r_modes.h"
#include "r_image.h"
#include "w_wad.h"
#include "w_texture.h"
#include "z_zone.h"

// current tip slots
drawtip_t tip_slots[MAXTIPSLOT];

// properties for fixed slots
#define FIXEDSLOTS  15

static s_tip_prop_t fixed_props[FIXEDSLOTS] =
{
	{  1, 0.50f, 0.50f, 0, "#FFFFFF", 1.0f }, 
	{  2, 0.20f, 0.25f, 1, "#FFFFFF", 1.0f },
	{  3, 0.20f, 0.75f, 1, "#FFFFFF", 1.0f },
	{  4, 0.50f, 0.50f, 0, "#3333FF", 1.0f },
	{  5, 0.20f, 0.25f, 1, "#3333FF", 1.0f },
	{  6, 0.20f, 0.75f, 1, "#3333FF", 1.0f },
	{  7, 0.50f, 0.50f, 0, "#FFFF00", 1.0f },
	{  8, 0.20f, 0.25f, 1, "#FFFF00", 1.0f },
	{  9, 0.20f, 0.75f, 1, "#FFFF00", 1.0f },
	{ 10, 0.50f, 0.50f, 0, "",        1.0f },
	{ 11, 0.20f, 0.25f, 1, "",        1.0f },
	{ 12, 0.20f, 0.75f, 1, "",        1.0f },
	{ 13, 0.50f, 0.50f, 0, "#33FF33", 1.0f },
	{ 14, 0.20f, 0.25f, 1, "#33FF33", 1.0f },
	{ 15, 0.20f, 0.75f, 1, "#33FF33", 1.0f } 
};


//
// Once-only initialisation.
//
void RAD_InitTips(void)
{
	for (int i=0; i < MAXTIPSLOT; i++)
	{
		drawtip_t *current = tip_slots + i;
		s_tip_prop_t *src = fixed_props + (i % FIXEDSLOTS);

		// initial properties
		Z_Clear(current, drawtip_t, 1);
		Z_MoveData(&current->p, src, s_tip_prop_t, 1);

		current->delay = -1;
		current->color = RGB_NO_VALUE;

		current->p.slot_num  = i;
	}
}

//
// Used when changing levels to clear any tips.
//
void RAD_ResetTips(void)
{
	// free any text strings
	for (int i=0; i < MAXTIPSLOT; i++)
	{
		drawtip_t *current = tip_slots + i;

		SV_FreeString(current->tip_text);
	}

	RAD_InitTips();
}


static void SetupTip(drawtip_t *cur)
{
	if (cur->tip_graphic)
		return;

	if (cur->color == RGB_NO_VALUE)
		cur->color = V_ParseFontColor(cur->p.color_name);
}


static void SendTip(rad_trigger_t *R, s_tip_t * tip, int slot)
{
	drawtip_t *current;

	SYS_ASSERT(0 <= slot && slot < MAXTIPSLOT);

	current = tip_slots + slot;

	current->delay = tip->display_time;

	SV_FreeString(current->tip_text);

	if (tip->tip_ldf)
		current->tip_text = SV_DupString(language[tip->tip_ldf]);
	else if (tip->tip_text)
		current->tip_text = SV_DupString(tip->tip_text);
	else
		current->tip_text = NULL;

	// send message to the console (unless it would clog it up)
	if (current->tip_text && current->tip_text != R->last_con_message)
	{
		CON_Printf("%s\n", current->tip_text);
		R->last_con_message = current->tip_text;
	}

	current->tip_graphic = tip->tip_graphic ?
		W_ImageLookup(tip->tip_graphic) : NULL;
	current->playsound   = tip->playsound ? true : false;
	current->scale       = tip->tip_graphic ? tip->gfx_scale : 1.0f;
	current->fade_time   = 0;

	// mark it as "set me up please"
	current->dirty = true;
}

//
// -AJA- 1999/09/07: Reworked to handle tips with multiple lines.
//
void RAD_DisplayTips(void)
{
	HUD_Reset();

	for (int slot=0; slot < MAXTIPSLOT; slot++)
	{
		drawtip_t *current = tip_slots + slot;

		// Is there actually a tip to display ?
		if (current->delay < 0)
			continue;

		if (current->dirty)
		{
			SetupTip(current);
			current->dirty = false;
		}

		// If the display time is up reset the tip and erase it.
		if (current->delay == 0)
		{
			current->delay = -1;
			continue;
		}

		// Make a noise when the tip is first displayed.
		// Note: This happens only once.

		if (current->playsound)
		{
            // SFX_FIXME: Use new form
			S_StartFX(sfxdefs.GetEffect("TINK"));
			current->playsound = false;
		}

		float alpha = current->p.translucency;

		if (alpha < 0.02f)
			continue;

		HUD_SetScale(current->scale);
		HUD_SetTextColor(current->color);
		HUD_SetAlpha(alpha);

		if (current->p.left_just)
			HUD_SetAlignment(-1, 0);
		else
			HUD_SetAlignment(0, 0);

		float x = current->p.x_pos * 320.0f;
		float y = current->p.y_pos * 200.0f;

		if (current->tip_graphic)
			HUD_DrawImage(x, y, current->tip_graphic);
		else
			HUD_DrawText(x, y, current->tip_text);

		HUD_SetAlignment();
		HUD_SetAlpha();
		HUD_SetScale();
		HUD_SetTextColor();
	}
}

//
// Does any tic-related RTS stuff.  For now, just update the tips.
//
void RAD_Ticker(void)
{
	for (int i=0; i < MAXTIPSLOT; i++)
	{
		drawtip_t *current = tip_slots + i;

		if (current->delay < 0)
			continue;

		if (current->delay > 0)
			current->delay--;

		// handle fading
		if (current->fade_time > 0)
		{
			float diff = current->fade_target - current->p.translucency;

			current->fade_time--;

			if (current->fade_time == 0)
				current->p.translucency = current->fade_target;
			else
				current->p.translucency += diff / (current->fade_time+1);
		}
	}
}


// --- Radius Trigger Actions -----------------------------------------------


void RAD_ActTip(rad_trigger_t *R, void *param)
{
	s_tip_t *tip = (s_tip_t *) param;

	// Only display the tip to the player that stepped into the radius
	// trigger.

	if (numplayers > 1 && (R->acti_players & (1 << consoleplayer)) == 0)
		return;

	SendTip(R, tip, R->tip_slot);
}

void RAD_ActTipProps(rad_trigger_t *R, void *param)
{
	s_tip_prop_t *tp = (s_tip_prop_t *) param;
	drawtip_t *current;

	if (numplayers > 1 && (R->acti_players & (1 << consoleplayer)) == 0)
		return;

	if (tp->slot_num >= 0)
		R->tip_slot = tp->slot_num;

	SYS_ASSERT(0 <= R->tip_slot && R->tip_slot < MAXTIPSLOT);

	current = tip_slots + R->tip_slot;

	if (tp->x_pos >= 0)
		current->p.x_pos = tp->x_pos;

	if (tp->y_pos >= 0)
		current->p.y_pos = tp->y_pos;

	if (tp->left_just >= 0)
		current->p.left_just = tp->left_just;

	if (tp->color_name)
		current->color = V_ParseFontColor(tp->color_name); 

	if (tp->translucency >= 0)
	{
		if (tp->time == 0)
			current->p.translucency = tp->translucency;
		else
		{
			current->fade_target = tp->translucency;
			current->fade_time = tp->time;
		}
	}

	// make tip system recompute some stuff
	current->dirty = true;
}

void RAD_ActShowMenu(rad_trigger_t *R, void *param)
{
	s_show_menu_t *menu = (s_show_menu_t *) param;

	if (numplayers > 1 && (R->acti_players & (1 << consoleplayer)) == 0)
		return;

	if (rts_menuactive)
	{
		// this is very unlikely, since RTS triggers do not run while
		// an RTS menu is active.  This menu simply fails.
		R->menu_result = 0;
		return;
	}

	RAD_StartMenu(R, menu);
}

void RAD_ActMenuStyle(rad_trigger_t *R, void *param)
{
	s_menu_style_t *mm = (s_menu_style_t *) param;

	SV_FreeString(R->menu_style_name);

	R->menu_style_name = SV_DupString(mm->style);
}

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
