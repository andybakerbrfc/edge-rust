//----------------------------------------------------------------------------
//  EDGE Specials Lines, Elevator & Floor Code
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
// -KM-  1998/09/01 Lines.ddf
// -ACB- 1998/09/13 Cleaned Up.
// -ACB- 2001/01/14 Added Elevator Types
//

#ifndef __P_SPEC__
#define __P_SPEC__

#include "ddf/main.h"
#include "r_defs.h"
#include "r_image.h"

#define MENU_GRAV_NORMAL  8


typedef struct light_s
{
	// type of light effect
	const lightdef_c *type;

	sector_t *sector;

	// countdown value to next change, or 0 if disabled
	int count;

	// dark and bright levels
	int minlight;
	int maxlight;

	// current direction for GLOW type, -1 down, +1 up
	int direction;

	// countdown value for FADE type
	int fade_count;
}
light_t;

typedef enum
{
	BWH_None,
	BWH_Top,
	BWH_Middle,
	BWH_Bottom
}
bwhere_e;

typedef struct button_s
{
	line_t *line;
	bwhere_e where;
	const image_c *bimage;
	int btimer;
	struct sfx_s *off_sound;
}
button_t;


typedef enum
{
    DIRECTION_UP     = +1,
    DIRECTION_WAIT   =  0,
    DIRECTION_DOWN   = -1,
    DIRECTION_STASIS = -2
}
plane_dir_e;


typedef struct plane_move_s
{
	const movplanedef_c *type;
	sector_t *sector;

	bool is_ceiling;
	bool is_elevator;

	float startheight;
	float destheight;
	float elev_height;
	float speed;
	int crush;  // damage, or 0 for no crushing

	// 1 = up, 0 = waiting at top, -1 = down
	int direction;
	int olddirection;

	int tag;

	// tics to wait when fully open
	int waited;

	bool sfxstarted;

	int newspecial;
	const image_c *new_image;
}
plane_move_t;

typedef struct slider_move_s
{
	const sliding_door_c *info;
	line_t *line;

	// current distance it has opened
	float opening;

	// target distance
	float target;

	// length of line
	float line_len;

	// 1 = opening, 0 = waiting, -1 = closing
	int direction;

	// tics to wait at the top
	int waited;

	bool sfxstarted;
	bool final_open;
}
slider_move_t;

extern linetype_c donut[2];

// Implemented in Rust: see src/play/p_spec.rs

// at map load
extern "C" void P_SpawnSpecials1(void);
extern "C" void P_SpawnSpecials2(int autotag);

// when needed
extern "C" bool P_UseSpecialLine(mobj_t * thing, line_t * line, int side,
    float open_bottom, float open_top);
extern "C" bool P_CrossSpecialLine(line_t *ld, int side, mobj_t * thing);
extern "C" void P_ShootSpecialLine(line_t *ld, int side, mobj_t * thing);
extern "C" void P_RemoteActivation(mobj_t * thing, int typenum, int tag,
    int side, trigger_e method);
extern "C" void P_PlayerInSpecialSector(struct player_s * pl, sector_t *sec);

// Info Needs....
extern "C" sector_t *P_FindSectorFromTag(int tag);

// for savegames
extern "C" void P_ClearSpecialLines(void);
extern "C" void P_ClearSpecialSectors(void);

// start an action...

// for savegames.  The functions with an index return NULL if there is no such
// plane or slider
extern "C" plane_move_t *P_NewActivePlane(void);
extern "C" slider_move_t *P_NewActiveSlider(void);
extern "C" int active_plane_count(void);
extern "C" plane_move_t *active_plane_at(int index);
extern "C" int active_slider_count(void);
extern "C" slider_move_t *active_slider_at(int index);

extern "C" void P_DestroyAllPlanes(void);
extern "C" void P_DestroyAllSliders(void);

extern "C" void P_AddSpecialLine(line_t *ld);
extern "C" void P_AddSpecialSector(sector_t *sec);
extern "C" void P_SectorChangeSpecial(sector_t *sec, int new_type);

// Implemented in Rust: see src/play/p_plane.rs
extern "C" bool EV_DoDonut(sector_t * s1, struct sfx_s * sfx[4]);
extern "C" bool EV_ManualPlane(line_t * line, mobj_t * thing, const movplanedef_c * type);
// bool EV_ManualElevator(line_t * line, mobj_t * thing, const elevatordef_c * type);

extern "C" bool EV_DoPlane(sector_t * sec, const movplanedef_c * type, sector_t * model);
extern "C" bool EV_DoSlider(line_t * door, line_t *act_line, mobj_t * thing,
		         const linetype_c * special);
extern "C" bool P_SectorIsLowering(sector_t *sec);

extern "C" {

//
//  P_LIGHTS
//
// Implemented in Rust: see src/play/p_lights.rs

bool EV_Lights(sector_t * sec, const lightdef_c * type);
void EV_LightTurnOn(int tag, int bright);

void P_RunLights(void);
light_t *P_NewLight(void);
void P_DestroyAllLights(void);

// for savegames.  light_at() returns NULL if there is no such light
int light_count(void);
light_t *light_at(int index);

void P_RunAmbientSFX(void);
void P_AddAmbientSFX(sector_t *sec, struct sfx_s *sfx);
void P_DestroyAllAmbientSFX(void);

//
//  P_FORCES
//
// Implemented in Rust: see src/play/p_forces.rs

void P_RunForces(void);
void P_DestroyAllForces(void);
void P_AddPointForce(sector_t *sec, float length);
void P_AddSectorForce(sector_t *sec, bool is_wind, float x_mag, float y_mag);

} // extern "C"

//
//  P_SWITCH
//
// Implemented in Rust: see src/play/p_switch.rs

extern "C" {

void P_InitSwitchList(void);
void P_ChangeSwitchTexture(line_t * line, bool useAgain, line_special_e specials, bool noSound);
void P_ClearButtons(void);
void P_UpdateButtons(void);
bool P_ButtonIsPressed(line_t *ld);

// for savegames.  button_at() returns NULL if there is no such button
button_t *new_button(void);
int button_count(void);
button_t *button_at(int index);

//
//  P_TELEPT
//
// Implemented in Rust: see src/play/p_telept.rs

bool EV_Teleport(line_t * line, int tag, mobj_t *thing, const teleportdef_c *def);

} // extern "C"

#endif // __P_SPEC__

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
