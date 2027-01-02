//----------------------------------------------------------------------------
//  EDGE Local Header for play sim functions 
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
// -ACB- 1998/07/27 Cleaned up, Can read it now :).
//

#ifndef __P_LOCAL__
#define __P_LOCAL__

#ifndef __R_LOCAL__
#include "r_local.h"
#endif

#include "p_blockmap.h"  // HACK!

#include "epi/arrays.h"

#define DEATHVIEWHEIGHT  6.0f
#define CROUCH_SLOWDOWN  0.5f

#define MLOOK_LIMIT    FLOAT_2_ANG(75.0f)

#define MAXMOVE      (200.0f)
#define STEPMOVE     (16.0f)
#define USERANGE     (64.0f)
#define USE_Z_RANGE  (32.0f)
#define MELEERANGE   (64.0f)
#define MISSILERANGE (2000.0f)

#define RESPAWN_DELAY  (TICRATE / 2)

// Weapon sprite speeds
#define LOWERSPEED (6.0f)
#define RAISESPEED (6.0f)

#define WPNLOWERSPEED (6.0f)
#define WPNRAISESPEED (6.0f)

#define WEAPONBOTTOM     128
#define WEAPONTOP        32

// follow a player exlusively for 3 seconds
#define BASETHRESHOLD 100

// -ACB- 2004/07/22 Moved here since its playsim related
#define DAMAGE_COMPUTE(var,dam)  \
    {  \
      (var) = (dam)->nominal;  \
      \
      if ((dam)->error > 0)  \
        (var) += (dam)->error * P_RandomNegPos() / 255.0f;  \
      else if ((dam)->linear_max > 0)  \
        (var) += ((dam)->linear_max - (var)) * P_Random() / 255.0f;  \
      \
      if ((var) < 0) (var) = 0;  \
    }

//
// P_ACTION
//
extern "C" void P_PlayerAttack(mobj_t * playerobj, const atkdef_c * attack);
extern "C" void P_SlammedIntoObject(mobj_t * object, mobj_t * objecthit);
extern "C" int P_MissileContact(mobj_t * object, mobj_t * objecthit);
extern "C" int P_BulletContact(mobj_t * object, mobj_t * objecthit,
					 float damage, const damage_c * damtype,
					 float x, float y, float z);
extern "C" void P_TouchyContact(mobj_t * touchy, mobj_t * victim);
extern "C" bool P_UseThing(mobj_t * user, mobj_t * thing, float open_bottom,
						float open_top);

//
// P_WEAPON
//
#define GRIN_TIME   (TICRATE * 2)

extern "C" void P_SetupPsprites(player_t * curplayer);
extern "C" void P_MovePsprites(player_t * curplayer);
extern "C" void P_DropWeapon(player_t * player);
extern "C" bool P_CheckWeaponSprite(weapondef_c *info);

extern "C" void P_DesireWeaponChange(player_t * p, int key);
extern "C" void P_NextPrevWeapon(player_t * p, int dir);
extern "C" void P_SelectNewWeapon(player_t * player, int priority, ammotype_e ammo);
extern "C" bool P_TryFillNewWeapon(player_t *p, int idx, ammotype_e ammo, int *qty);
extern "C" void P_FillWeapon(player_t *p, int slot);

//
// P_USER
//
extern "C" void P_CreatePlayer(int pnum, bool is_bot);
extern "C" void P_DestroyAllPlayers(void);
extern "C" void P_GiveInitialBenefits(player_t *player, const mobjtype_c *info);

extern "C" void P_PlayerThink(player_t * player);
extern "C" void P_UpdateAvailWeapons(player_t *p);
extern "C" void P_UpdateTotalArmour(player_t *p);

extern "C" bool P_AddWeapon(player_t *player, weapondef_c *info, int *index);
extern "C" bool P_RemoveWeapon(player_t *player, weapondef_c *info);
extern "C" bool P_PlayerSwitchWeapon(player_t *player, weapondef_c *choice);
extern "C" void P_PlayerJump(player_t *pl, float dz, int wait);

//
// P_MOBJ
//
#define ONFLOORZ   ((float)INT_MIN)
#define ONCEILINGZ ((float)INT_MAX)

// -ACB- 1998/07/30 Start Pointer the item-respawn-que.
extern iteminque_t *itemquehead;

// -ACB- 1998/08/27 Start Pointer in the mobj list.
extern mobj_t *mobjlisthead;

extern "C" void P_RemoveMobj(mobj_t * th);
extern "C" statenum_t P_MobjFindLabel(mobj_t * mobj, const char *label);
extern "C" bool P_SetMobjState(mobj_t * mobj, statenum_t state);
extern "C" bool P_SetMobjStateDeferred(mobj_t * mobj, statenum_t state, int tic_skip);
extern "C" void P_SetMobjDirAndSpeed(mobj_t * mobj, angle_t angle, float slope, float speed);
extern "C" void P_SpawnPuff(float x, float y, float z, const mobjtype_c * puff, angle_t angle);
extern "C" void P_SpawnBlood(float x, float y, float z, float damage, angle_t angle, const mobjtype_c * blood);
extern "C" void P_RemoveQueuedMobjs(bool force_all);

// -ACB- 1998/08/02 New procedures for DDF etc...
extern "C" void P_MobjExplodeMissile(mobj_t * missile);
extern "C" mobj_t *P_MobjCreateObject(float x, float y, float z, const mobjtype_c * type);

// -ACB- 2005/05/06 Sound Effect Category Support
extern "C" int P_MobjGetSfxCategory(const mobj_t *mo);

// Needed by savegame code.
extern "C" void P_RemoveAllMobjs(void);
extern "C" void P_RemoveItemsInQue(void);
extern "C" void P_ClearAllStaleRefs(void);


//
// P_ENEMY
//

typedef struct 
{
	int number;

	// FIXME: big troubles if one of these objects disappears.
	struct mobj_s ** targets;
}
shoot_spot_info_t;

extern dirtype_e opposite[];
extern dirtype_e diags[];
extern float xspeed[8];
extern float yspeed[8];
extern shoot_spot_info_t brain_spots;

extern "C" void P_NoiseAlert(player_t *p);
extern "C" void P_NewChaseDir(mobj_t * actor);
bool P_CreateAggression(mobj_t * actor);
bool P_CheckMeleeRange(mobj_t * actor);
bool P_CheckMissileRange(mobj_t * actor);
extern "C" bool P_Move(mobj_t * actor, bool path);
extern "C" bool P_LookForPlayers(mobj_t * actor, angle_t range);
extern "C" void P_LookForShootSpots(const mobjtype_c *spot_type);
extern "C" void P_FreeShootSpots(void);

//
// P_MAPUTL
//

// Implemented in Rust: see src/play/p_maputl.rs
extern "C" float P_ApproxDistance_2D(float dx, float dy);
extern "C" float P_ApproxDistance_3D(float dx, float dy, float dz);

inline float P_ApproxDistance(float dx, float dy)
{
	return P_ApproxDistance_2D(dx, dy);
}
inline float P_ApproxDistance(float dx, float dy, float dz)
{
	return P_ApproxDistance_3D(dx, dy, dz);
}

extern "C" {

float P_ApproxSlope(float dx, float dy, float dz);
int P_PointOnDivlineSide(float x, float y, divline_t *div);
void P_ComputeIntersection(divline_t *div,
		float x1, float y1, float x2, float y2,
		float *ix, float *iy);
int P_BoxOnLineSide(const float * tmbox, line_t * ld);
int P_BoxOnDivLineSide(const float * tmbox, divline_t *div);

int P_FindThingGap(vgap_t * gaps, int gap_num, float z1, float z2);
void P_ComputeGaps(line_t * ld);
float P_ComputeThingGap(mobj_t * thing, sector_t * sec, float z, float * f, float * c);
void P_AddExtraFloor(sector_t *sec, line_t *line);
void P_RecomputeGapsAroundSector(sector_t *sec);
void P_FloodExtraFloors(sector_t *sector);

bool P_ThingsOnLine(line_t *ld);

} // extern "C"


//
// P_MAP
//

typedef enum
{
	// sector move is completely OK
	CHKMOV_Ok = 0,

	// sector move would crush something, but OK
	CHKMOV_Crush = 1,

	// sector can't move (solid floor or uncrushable thing)
	CHKMOV_Nope = 2
}
check_sec_move_e;

// Implemented in Rust: see src/play/p_map.rs

extern bool mobj_hit_sky;
extern line_t *blockline;

// the special lines which the last movement hit
extern "C" int P_SpecHitCount(void);
extern "C" void P_SpecHitIterator(void (*func)(line_t *ld, void *data), void *data);

extern "C" void P_MapInit(void);
extern "C" bool P_MapCheckBlockingLine(mobj_t * thing, mobj_t * spawnthing);
extern "C" mobj_t *P_MapFindCorpse(mobj_t * thing);
extern "C" mobj_t *P_MapTargetAutoAim(mobj_t * source, angle_t angle, float distance, bool force_aim);
extern "C" void P_TargetTheory(mobj_t * source, mobj_t * target, float *x, float *y, float *z);

extern "C" mobj_t *P_AimLineAttack(mobj_t * t1, angle_t angle, float distance, float *slope);
void P_UpdateMultipleFloors(sector_t * sector);
extern "C" bool P_CheckSolidSectorMove(sector_t *sec, bool is_ceiling, float dh);
extern "C" bool P_SolidSectorMove(sector_t *sec, bool is_ceiling, float dh, int crush = 10, bool nocarething = false);
extern "C" bool P_CheckAbsPosition(mobj_t * thing, float x, float y, float z);
// Implemented in Rust: see src/play/p_sight.rs
extern "C" bool P_CheckSight(mobj_t * src, mobj_t * dest);
extern "C" bool P_CheckSightToPoint(mobj_t * src, float x, float y, float z);
extern "C" bool P_CheckSightApproxVert(mobj_t * src, mobj_t * dest);
extern "C" void P_RadiusAttack(mobj_t * spot, mobj_t * source, float radius, float damage, const damage_c * damtype, bool thrust_only);

extern "C" bool P_TeleportMove(mobj_t * thing, float x, float y, float z);
extern "C" bool P_TryMove(mobj_t * thing, float x, float y);
extern "C" void P_SlideMove(mobj_t * mo, float x, float y);
extern "C" void P_LineAttack(mobj_t * t1, angle_t angle, float distance, float slope, float damage, const damage_c * damtype, const mobjtype_c *puff);


//
// P_SETUP
//
// 23-6-98 KM Short*s changed to int*s, for bigger, better blockmaps
// -AJA- 2000/07/31: line data changed back to shorts.
//


//
// P_INTER
//

extern "C" void P_TouchSpecialThing(mobj_t * special, mobj_t * toucher);
extern "C" void P_ThrustMobj(mobj_t * target, mobj_t * inflictor, float thrust);
extern "C" void P_DamageMobj(mobj_t * target, mobj_t * inflictor, mobj_t * source,
		float amount, const damage_c * damtype = NULL, bool weak_spot = false);
extern "C" void P_TelefragMobj(mobj_t * target, mobj_t * inflictor,
		const damage_c * damtype = NULL);
extern "C" void P_KillMobj(mobj_t * source, mobj_t * target,
		const damage_c * damtype = NULL, bool weak_spot = false);
extern "C" bool P_GiveBenefitList(player_t *player, mobj_t *special, benefit_t *list, bool lose_em);

//
// P_SPEC
//
#include "p_spec.h"

extern "C" linetype_c* P_LookupLineType(int num);
extern "C" sectortype_c* P_LookupSectorType(int num);

#endif // __P_LOCAL__

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
