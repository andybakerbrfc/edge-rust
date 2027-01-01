//----------------------------------------------------------------------------
//  EDGE Game State Checksum
//----------------------------------------------------------------------------
//
//  Copyright (c) 2026  The EDGE Team.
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
//  Used by tests/gameplay.rs to prove that gameplay has not changed.  The
//  reference checksums were recorded by adding this file to the original
//  C++ version, so any change here means recording them again.
//

#include "i_defs.h"

#include <string.h>

#include <vector>

#include "ddf/main.h"
#include "ddf/line.h"
#include "dm_state.h"
#include "e_player.h"
#include "e_statehash.h"
#include "m_random.h"
#include "p_local.h"
#include "p_spec.h"
#include "r_defs.h"
#include "r_state.h"
#include "rad_defs.h"
#include "rad_trig.h"

extern std::vector<plane_move_t *>  active_planes;
extern std::vector<slider_move_t *> active_sliders;
extern std::vector<button_t *>      active_buttons;

// 64-bit FNV-1a
static unsigned long long hash;

static void AddBytes(const void *data, size_t len)
{
	const unsigned char *p = (const unsigned char *)data;

	for (; len > 0; len--, p++)
		hash = (hash ^ *p) * 1099511628211ULL;
}

template <typename T> static void Add(T value)
{
	AddBytes(&value, sizeof(value));
}

// Pointers are different each time the game runs, hence everything
// below is identified by a number or a name.

static void AddPlayerWeapons(const player_t *p)
{
	for (int w = 0; w < MAXWEAPONS; w++)
	{
		const playerweapon_t *pw = &p->weapons[w];

		Add(pw->owned);
		if (! pw->owned) continue;

		const char *name = pw->info->name.c_str();
		AddBytes(name, strlen(name));

		Add(pw->flags);
		Add(pw->clip_size[0]); Add(pw->clip_size[1]);
	}

	Add((int)p->ready_wp); Add((int)p->pending_wp);

	for (int k = 0; k < 10; k++)
		Add((int)p->key_choices[k]);

	for (int i = 0; i < NUMPSPRITES; i++)
	{
		const pspdef_t *psp = &p->psprites[i];

		Add(psp->state ? (int)(psp->state - states) : -1);
		Add(psp->tics);
	}

	Add(p->refire);
	Add(p->remember_atk[0]); Add(p->remember_atk[1]);
}

static void AddPlayerKeysAndPowers(const player_t *p)
{
	Add((int)p->cards);

	for (int i = 0; i < NUMPOWERS; i++)
		Add(p->powers[i]);

	Add(p->keep_powers);
}

// The lines, and what they have set in motion.
static void AddLines(void)
{
	for (int i = 0; i < numlines; i++)
	{
		const line_t *ld = &lines[i];

		// the renderer sets MLF_Mapped for lines which it has drawn,
		// hence this depends on the size of the screen
		Add(ld->flags & ~MLF_Mapped);
		Add(ld->tag);
		Add(ld->count);
		Add(ld->special ? ld->special->number : 0);
	}

	for (size_t i = 0; i < active_planes.size(); i++)
	{
		const plane_move_t *pm = active_planes[i];

		Add((int)(pm->sector - sectors));
		Add(pm->is_ceiling); Add(pm->is_elevator);
		Add(pm->startheight); Add(pm->destheight);
		Add(pm->crush);
		Add(pm->direction);
		Add(pm->tag);
		Add(pm->newspecial);

		// the other fields are only set when they are needed,
		// and contain garbage until then
		int dir = pm->direction;

		if (dir == DIRECTION_STASIS)
		{
			dir = pm->olddirection;
			Add(dir);
		}

		if (dir == DIRECTION_WAIT)
			Add(pm->waited);
		else
			Add(pm->speed);
	}

	for (size_t i = 0; i < active_sliders.size(); i++)
	{
		const slider_move_t *sm = active_sliders[i];

		Add((int)(sm->line - lines));
		Add(sm->opening); Add(sm->target);
		Add(sm->direction);

		if (sm->direction == DIRECTION_WAIT)
			Add(sm->waited);

		Add(sm->final_open);
	}

	// entries which are not in use have no line
	for (size_t i = 0; i < active_buttons.size(); i++)
	{
		const button_t *b = active_buttons[i];
		if (! b->line) continue;

		Add((int)(b->line - lines));
		Add((int)b->where);
		Add(b->btimer);
	}
}

static int ScriptPosition(const rad_trigger_t *trig)
{
	int pos = 0;

	for (const rts_state_t *st = trig->info->first_state; st; st = st->next, pos++)
		if (st == trig->state)
			return pos;

	return -1;
}

static void AddScripts(void)
{
	for (const rad_trigger_t *trig = active_triggers; trig; trig = trig->next)
	{
		Add(ScriptPosition(trig));
		Add(trig->wait_tics);
		Add(trig->disabled); Add(trig->activated);
		Add(trig->acti_players);
		Add(trig->repeats_left); Add(trig->repeat_delay);
		Add(trig->menu_result);
		Add(trig->wud_tag); Add(trig->wud_count);
	}
}

// returns 0 when no level is being played
unsigned long long E_GameStateHash(void)
{
	if (gamestate != GS_LEVEL)
		return 0;

	hash = 14695981039346656037ULL;

	Add(P_ReadRandomState());

	for (int i = 0; i < numsectors; i++)
	{
		Add(sectors[i].f_h);
		Add(sectors[i].c_h);
		Add(sectors[i].props.lightlevel);
	}

	for (const mobj_t *mo = mobjlisthead; mo; mo = mo->next)
	{
		Add(mo->x); Add(mo->y); Add(mo->z);
		Add(mo->mom.x); Add(mo->mom.y); Add(mo->mom.z);
		Add(mo->angle); Add(mo->vertangle);
		Add(mo->health);
		Add(mo->flags); Add(mo->extendedflags); Add(mo->hyperflags);
		Add(mo->tics);
		Add(mo->state ? (int)(mo->state - states) : -1);
		Add((int)mo->movedir); Add(mo->movecount);
		Add(mo->reactiontime); Add(mo->threshold);
	}

	for (int pnum = 0; pnum < MAXPLAYERS; pnum++)
	{
		const player_t *p = players[pnum];
		if (! p) continue;

		Add(pnum);
		Add(p->health);

		for (int a = 0; a < NUMARMOUR; a++)
			Add(p->armours[a]);

		for (int a = 0; a < NUMAMMO; a++)
			Add(p->ammo[a].num);

		AddPlayerWeapons(p);
		AddPlayerKeysAndPowers(p);
	}

	AddLines();
	AddScripts();

	return hash;
}

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
