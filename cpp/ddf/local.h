//----------------------------------------------------------------------------
//  EDGE Data Definition File Code (Local Header)
//----------------------------------------------------------------------------
// 
//  Copyright (c) 1999-2008  The EDGE Team.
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

#ifndef __DDF_LOCAL_H__
#define __DDF_LOCAL_H__

#include "epi/epi.h"
#include "epi/str_format.h"

#include "types.h"
#include "main.h"
#include "states.h"

// DDF_MAIN Code (main init & generic functions).

extern int cur_ddf_line_num;
extern std::string cur_ddf_filename;
extern std::string cur_ddf_entryname;
extern std::string cur_ddf_linedata;

void DDF_Error    (const char *err, ...) GCCATTR((format (printf,1,2)));
void DDF_Warning  (const char *err, ...) GCCATTR((format (printf,1,2)));
void DDF_WarnError(const char *err, ...) GCCATTR((format (printf,1,2)));


// DDF_ANIM Code
void DDF_AnimInit (void);

// DDF_ATK Code
void DDF_AttackInit (void);

// DDF_GAME Code
void DDF_GameInit (void);

// DDF_LANG Code
void DDF_LanguageInit (void);

// DDF_LEVL Code
void DDF_LevelInit (void);

// DDF_LINE Code
void DDF_LinedefInit (void);

#define EMPTY_COLMAP_NAME  "_NONE_"
#define EMPTY_COLMAP_NUM   -777

// DDF_MOBJ Code  (Moving Objects)
void DDF_MobjInit (void);

// DDF_MUS Code
void DDF_MusicPlaylistInit (void);

// DDF_STAT Code
void DDF_StateInit (void);


// DDF_SECT Code
void DDF_SectorInit (void);

// DDF_SFX Code
void DDF_SFXInit (void);

// DDF_SWTH Code
// -KM- 1998/07/31 Switch and Anim ddfs.
void DDF_SwitchInit (void);

// DDF_WEAP Code
void DDF_WeaponInit (void);

// DDF_COLM Code -AJA- 1999/07/09.
void DDF_ColmapInit (void);

// DDF_FONT Code -AJA- 2004/11/13.
void DDF_FontInit (void);

// DDF_STYLE Code -AJA- 2004/11/14.
void DDF_StyleInit (void);

// DDF_FONT Code -AJA- 2004/11/18.
void DDF_ImageInit (void);

#endif //__DDF_LOCAL_H__*/

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
