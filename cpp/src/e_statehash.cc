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

#include "dm_state.h"
#include "e_player.h"
#include "e_statehash.h"
#include "m_random.h"
#include "p_local.h"
#include "r_defs.h"
#include "r_state.h"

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
	}

	return hash;
}

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
