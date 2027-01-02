//----------------------------------------------------------------------------
//  EDGE WAD Support Code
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
// This file contains various levels of support for using sprites and
// flats directly from a PWAD as well as some minor optimisations for
// patches. Because there are some PWADs that do arcane things with
// sprites, it is possible that this feature may not always work (at
// least, not until I become aware of them and support them) and so
// this feature can be turned off from the command line if necessary.
//
// -MH- 1998/03/04
//
//
// Most of this is in Rust now: see crates/edge-lump and src/w_wad.rs.
// Here is what needs types of C++.
//

#include "i_defs.h"

#include "epi/file.h"
#include "epi/file_memory.h"
#include "epi/utility.h"

#include "ddf/main.h"
#include "ddf/anim.h"
#include "ddf/colormap.h"
#include "ddf/font.h"
#include "ddf/image.h"
#include "ddf/style.h"
#include "ddf/switch.h"

#include "dm_data.h"
#include "dm_defs.h"
#include "dm_state.h"
#include "dm_structs.h"
#include "dstrings.h"
#include "e_main.h"
#include "e_search.h"
#include "m_argv.h"
#include "m_misc.h"
#include "r_image.h"
#include "rad_trig.h"
#include "vm_coal.h"
#include "w_wad.h"
#include "z_zone.h"

void W_ReadCoalLumps(void)
{
	bool external_ddf = (M_GetParm("-ddf") != NULL);

	for (int f = 0; f < W_GetNumFiles(); f++)
	{
		int kind = wad_file_kind(f);
		const char *file_name = wad_file_path(f);

		if (kind > FLKIND_Lump)
			continue;

		// -ddf : the external scripts have been loaded instead
		if (external_ddf && (kind == FLKIND_EWad || kind == FLKIND_DWad))
			continue;

		int coal_api  = wad_file_definition(f, "COALAPI");
		int coal_huds = wad_file_definition(f, "COALHUDS");

		if (kind == FLKIND_EWad && coal_api < 0)
			I_Error("COALAPI lump not found in %s\n", file_name);

		if (coal_api >= 0)
			VM_LoadLumpOfCoal(coal_api);

		if (coal_huds >= 0)
			VM_LoadLumpOfCoal(coal_huds);
	}
}

// Reads the lump in the cache, and keeps it there until it is closed.
class lump_file_c : public epi::mem_file_c
{
private:
	const void *lump;

public:
	lump_file_c(const void *_lump, int length) :
		epi::mem_file_c((const byte *)_lump, length, false), lump(_lump)
	{ }

	~lump_file_c()
	{
		W_DoneWithLump(lump);
	}
};

epi::file_c *W_OpenLump(int lump)
{
	return new lump_file_c(W_CacheLumpNum(lump), W_LumpLength(lump));
}

epi::file_c *W_OpenLump(const char *name)
{
	return W_OpenLump(W_GetNumForName(name));
}

std::vector<int> W_GetListLumps(int file, lumplist_e which)
{
	std::vector<int> lumps(wad_list_size(file, which));

	for (size_t i = 0; i < lumps.size(); i++)
		lumps[i] = wad_list_lump(file, which, (int)i);

	return lumps;
}

void W_ProcessTX_HI(void)
{
	// Add the textures that occur in between TX_START/TX_END markers

	// TODO: collect names, remove duplicates

	for (int file = 0; file < W_GetNumFiles(); file++)
	{
		std::vector<int> lumps = W_GetListLumps(file, LMPLST_Textures);

		for (size_t i = 0; i < lumps.size(); i++)
		{
			int lump = lumps[i];
			W_ImageAddTX(lump, W_GetLumpName(lump), false);
		}
	}

	// Add the textures that occur in between HI_START/HI_END markers

	for (int file = 0; file < W_GetNumFiles(); file++)
	{
		std::vector<int> lumps = W_GetListLumps(file, LMPLST_HiRes);

		for (size_t i = 0; i < lumps.size(); i++)
		{
			int lump = lumps[i];
			W_ImageAddTX(lump, W_GetLumpName(lump), true);
		}
	}
}

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
