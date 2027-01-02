//----------------------------------------------------------------------------
//  EDGE Data Definition File Code (Linedefs)
//----------------------------------------------------------------------------
// 
//  Copyright (c) 1999-2011  The EDGE Team.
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
// Line Definitions Setup and Parser Code
//
// -KM- 1998/09/01 Written.
// -ACB- 1998/09/06 Beautification: cleaned up so I can read it :).
// -KM- 1998/10/29 New types of linedefs added: colourmap, sound, friction, gravity
//                  auto, singlesided, music, lumpcheck
//                  Removed sector movement to ddf_main.c, so can be accesed by
//                  ddf_sect.c
//
// -ACB- 2001/02/04 DDF_GetSecHeightReference moved to p_plane.c
//

#include "local.h"

#include <limits.h>

#include "line.h"


#define DDF_LineHashFunc(x)  (((x) + LOOKUP_CACHESIZE) % LOOKUP_CACHESIZE)

// -KM- 1999/01/29 Improved scrolling.
// Scrolling
typedef enum
{
	dir_none  = 0,
	dir_vert  = 1,
	dir_up    = 2,
	dir_horiz = 4,
	dir_left  = 8
}
scrolldirs_e;

linetype_container_c linetypes;		// <-- User-defined

static linetype_c *default_linetype;


typedef struct
{
	const char *s;
	scrolldirs_e dir;
}
scroll_kludge_t;


static struct  // FIXME: APPLIES TO NEXT 3 TABLES !
{
	const char *s;
	int n;
}

// FIXME: use keytype_names (in ddf_mobj.c)
s_keys[] =
{
	{ "NONE",           KF_NONE },

	{ "BLUE_CARD",      KF_BlueCard },
	{ "YELLOW_CARD",    KF_YellowCard },
	{ "RED_CARD",       KF_RedCard },
	{ "BLUE_SKULL",     KF_BlueSkull },
	{ "YELLOW_SKULL",   KF_YellowSkull },
	{ "RED_SKULL",      KF_RedSkull },
	{ "GREEN_CARD",     KF_GreenCard },
	{ "GREEN_SKULL",    KF_GreenSkull },

	{ "GOLD_KEY",       KF_GoldKey },
	{ "SILVER_KEY",     KF_SilverKey },
	{ "BRASS_KEY",      KF_BrassKey },
	{ "COPPER_KEY",     KF_CopperKey },
	{ "STEEL_KEY",      KF_SteelKey },
	{ "WOODEN_KEY",     KF_WoodenKey },
	{ "FIRE_KEY",       KF_FireKey },
	{ "WATER_KEY",      KF_WaterKey },

	// backwards compatibility
	{ "REQUIRES_ALL", KF_STRICTLY_ALL |
	                  KF_BlueCard | KF_YellowCard | KF_RedCard |
	                  KF_BlueSkull | KF_YellowSkull | KF_RedSkull }
}
,

s_trigger[] =
{
	{ "WALK",  line_walkable },
	{ "PUSH",  line_pushable },
	{ "SHOOT", line_shootable },
	{ "MANUAL", line_manual }
}
,

s_activators[] =
{
	{ "PLAYER",  trig_player } ,
	{ "MONSTER", trig_monster },
	{ "OTHER",   trig_other },
	{ "NOBOT",   trig_nobot } ,

	// obsolete stuff
	{ "MISSILE", 0 }
};

//
// DDF_LinedefInit
//
void DDF_LinedefInit(void)
{
	linetypes.Reset();
	
	default_linetype = new linetype_c();
	default_linetype->number = 0;
}

#define TELSP_AllSame  \
    ((teleportspecial_e)(TELSP_Relative | TELSP_SameHeight | \
	  TELSP_SameSpeed | TELSP_SameOffset))

#define TELSP_Preserve  \
    ((teleportspecial_e)(TELSP_SameAbsDir | TELSP_SameHeight | TELSP_SameSpeed))


//----------------------------------------------------------------------------


// --> Donut definition class

//
// donutdef_c Constructor
//
donutdef_c::donutdef_c()
{
}

//
// donutdef_c Copy constructor
//
donutdef_c::donutdef_c(donutdef_c &rhs)
{
	Copy(rhs);
}

//
// donutdef_c Destructor
//
donutdef_c::~donutdef_c()
{
}

//
// donutdef_c::Copy()
//
void donutdef_c::Copy(donutdef_c &src)
{
	dodonut = src.dodonut;

	// FIXME! Strip out the d_ since we're not trying to
	// to differentiate them now?
	d_sfxin = src.d_sfxin; 
	d_sfxinstop = src.d_sfxinstop;
	d_sfxout = src.d_sfxout; 
	d_sfxoutstop = src.d_sfxoutstop;
}

//
// donutdef_c::Default()
//
void donutdef_c::Default()
{
	dodonut = false;
	d_sfxin = NULL;
	d_sfxinstop = NULL;
	d_sfxout = NULL; 
	d_sfxoutstop = NULL;
}

//
// donutdef_c assignment operator
//
donutdef_c& donutdef_c::operator=(donutdef_c &rhs)
{
	if(&rhs != this)
		Copy(rhs);

	return *this;
}


// --> Extrafloor definition class

//
// extrafloordef_c Constructor
//
extrafloordef_c::extrafloordef_c()
{
}

//
// extrafloordef_c Copy constructor
//
extrafloordef_c::extrafloordef_c(extrafloordef_c &rhs)
{
	Copy(rhs);
}

//
// extrafloordef_c Destructor
//
extrafloordef_c::~extrafloordef_c()
{
}

//
// extrafloordef_c::Copy()
//
void extrafloordef_c::Copy(extrafloordef_c &src)
{
	control = src.control;
	type = src.type;
}

//
// extrafloordef_c::Default()
//
void extrafloordef_c::Default()
{
	control = EFCTL_None;
	type = EXFL_None;
}

//
// extrafloordef_c assignment operator
//
extrafloordef_c& extrafloordef_c::operator=(extrafloordef_c &rhs)
{
	if(&rhs != this)
		Copy(rhs);

	return *this;
}


// --> Ladder definition class

//
// ladderdef_c Constructor
//
ladderdef_c::ladderdef_c()
{
}

//
// ladderdef_c Copy constructor
//
ladderdef_c::ladderdef_c(ladderdef_c &rhs)
{
	Copy(rhs);
}

//
// ladderdef_c Destructor
//
ladderdef_c::~ladderdef_c()
{
}

//
// ladderdef_c::Copy()
//
void ladderdef_c::Copy(ladderdef_c &src)
{
	height = src.height;
}

//
// ladderdef_c::Default()
//
void ladderdef_c::Default()
{
	height = 0.0f;
}

//
// ladderdef_c assignment operator
//
ladderdef_c& ladderdef_c::operator=(ladderdef_c &rhs)
{
	if(&rhs != this)
		Copy(rhs);

	return *this;
}

// --> Light effect definition class

//
// lightdef_c Constructor
//
lightdef_c::lightdef_c()
{
}

//
// lightdef_c Copy constructor
//
lightdef_c::lightdef_c(lightdef_c &rhs)
{
	Copy(rhs);
}

//
// lightdef_c Destructor
//
lightdef_c::~lightdef_c()
{
}

//
// lightdef_c::Copy()
//
void lightdef_c::Copy(lightdef_c &src)
{
	type = src.type;
	level = src.level;
	chance = src.chance;
	darktime = src.darktime;
	brighttime = src.brighttime;
	sync = src.sync;
	step = src.step;
}

//
// lightdef_c::Default()
//
void lightdef_c::Default()
{
	type = LITE_None;
	level = 64;
	chance = PERCENT_MAKE(50);
	darktime = 0;
	brighttime = 0;
	sync = 0;
	step = 8;
}

//
// lightdef_c assignment operator
//
lightdef_c& lightdef_c::operator=(lightdef_c &rhs)
{
	if(&rhs != this)
		Copy(rhs);

	return *this;
}

// --> Moving plane definition class

//
// movplanedef_c Constructor
//
movplanedef_c::movplanedef_c()
{
}

//
// movplanedef_c Copy constructor
//
movplanedef_c::movplanedef_c(movplanedef_c &rhs)
{
	Copy(rhs);
}

//
// movplanedef_c Destructor
//
movplanedef_c::~movplanedef_c()
{
}

//
// movplanedef_c::Copy()
//
void movplanedef_c::Copy(movplanedef_c &src)
{
	type = src.type;
	is_ceiling = src.is_ceiling;
	speed_up = src.speed_up;
	speed_down = src.speed_down;
	destref = src.destref;
	dest = src.dest;
	otherref = src.otherref;
	other = src.other;
	crush_damage = src.crush_damage;
	tex = src.tex;
	wait = src.wait;
    prewait = src.prewait;
	sfxstart = src.sfxstart;
	sfxup = src.sfxup;
	sfxdown = src.sfxdown;
	sfxstop = src.sfxstop;
	scroll_angle = src.scroll_angle;
	scroll_speed = src.scroll_speed;
	ignore_texture = src.ignore_texture;
}

//
// movplanedef_c::Default()
//
void movplanedef_c::Default(movplanedef_c::default_e def)
{
	type = mov_undefined;

	if (def == DEFAULT_CeilingLine || def == DEFAULT_CeilingSect)
		is_ceiling = true;
	else
		is_ceiling = false;

	switch (def)
	{
		case DEFAULT_CeilingLine:
		case DEFAULT_FloorLine:
		{
			speed_up = -1;
			speed_down = -1;
			break;
		}
		
		case DEFAULT_DonutFloor:
		{
			speed_up = FLOORSPEED/2;
			speed_down = FLOORSPEED/2;
			break;
		}
		
		default:
		{
			speed_up = 0;
			speed_down = 0;
			break;
		}
	}
	
	destref = REF_Absolute;

	// FIXME!!! Why are we using INT_MAX with a fp number?
	dest = (def != DEFAULT_DonutFloor) ? 0.0f : (float)INT_MAX;
	
	switch (def)
	{
		case DEFAULT_CeilingLine:
		{
			otherref = (heightref_e)(REF_Current|REF_CEILING);
			break;
		}
		
		case DEFAULT_FloorLine:
		{
			otherref = (heightref_e)(REF_Surrounding|REF_HIGHEST|REF_INCLUDE);
			break;
		}
		
		default:
		{
			otherref = REF_Absolute;
			break;
		}
	}
	
	// FIXME!!! Why are we using INT_MAX with a fp number?
	other = (def != DEFAULT_DonutFloor) ? 0.0f : (float)INT_MAX;

	crush_damage = 0;

	tex.clear();
	
	wait = 0;
	prewait = 0;
	
	sfxstart = NULL;
	sfxup = NULL;
	sfxdown = NULL;
	sfxstop = NULL;
	
	scroll_angle = 0;
	scroll_speed = 0.0f;

	ignore_texture = false;
}

//
// movplanedef_c assignment operator
//
movplanedef_c& movplanedef_c::operator=(movplanedef_c &rhs)
{
	if(&rhs != this)
		Copy(rhs);

	return *this;
}

// --> Sliding door definition class

//
// sliding_door_c Constructor
//
sliding_door_c::sliding_door_c()
{
}

//
// sliding_door_c Copy constructor
//
sliding_door_c::sliding_door_c(sliding_door_c &rhs)
{
	Copy(rhs);
}

//
// sliding_door_c Destructor
//
sliding_door_c::~sliding_door_c()
{
}

//
// sliding_door_c::Copy()
//
void sliding_door_c::Copy(sliding_door_c &src)
{
	type = src.type;
	speed = src.speed;
	wait = src.wait;
	see_through = src.see_through;
	distance = src.distance;
	sfx_start = src.sfx_start;
	sfx_open = src.sfx_open;	
	sfx_close = src.sfx_close;
	sfx_stop = src.sfx_stop;
}

//
// sliding_door_c::Default()
//
void sliding_door_c::Default()
{
	type = SLIDE_None;   
	speed =4.0f;          
	wait = 150;          
	see_through = false;        
	distance = PERCENT_MAKE(90); 
	sfx_start =	sfx_None;
	sfx_open = sfx_None;
	sfx_close = sfx_None;
	sfx_stop = sfx_None;
}

//
// sliding_door_c assignment operator
//
sliding_door_c& sliding_door_c::operator=(sliding_door_c &rhs)
{
	if(&rhs != this)
		Copy(rhs);

	return *this;
}

// --> Teleport point definition class

//
// teleportdef_c Constructor
//
teleportdef_c::teleportdef_c()
{
}

//
// teleportdef_c Copy constructor
//
teleportdef_c::teleportdef_c(teleportdef_c &rhs)
{
	Copy(rhs);
}

//
// teleportdef_c Destructor
//
teleportdef_c::~teleportdef_c()
{
}

//
// teleportdef_c::Copy()
//
void teleportdef_c::Copy(teleportdef_c &src)
{
	teleport = src.teleport;
	
	inspawnobj = src.inspawnobj;	
	inspawnobj_ref = src.inspawnobj_ref;
	
	outspawnobj = src.outspawnobj;	
	outspawnobj_ref = src.outspawnobj_ref;

	special = src.special;
	delay = src.delay;
}

//
// teleportdef_c::Default()
//
void teleportdef_c::Default()
{
	teleport = false;
	
	inspawnobj = NULL;	
	inspawnobj_ref.clear();
	
	outspawnobj = NULL;      	
	outspawnobj_ref.clear(); 

	delay = 0;
	special = TELSP_None;
}

//
// teleportdef_c assignment operator
//
teleportdef_c& teleportdef_c::operator=(teleportdef_c &rhs)
{
	if(&rhs != this)
		Copy(rhs);

	return *this;
}

// --> Line definition type class

//
// linetype_c Constructor
//
linetype_c::linetype_c() : number(0)
{
	Default();
}

//
// linetype_c Destructor
//
linetype_c::~linetype_c()
{
}
	

void linetype_c::Default(void)
{
	newtrignum = 0;
	type = line_none;
	obj = trig_none;
	keys = KF_NONE;
	count = -1;

	f.Default(movplanedef_c::DEFAULT_FloorLine);		
	c.Default(movplanedef_c::DEFAULT_CeilingLine);		

	d.Default();		// Donut
	s.Default();		// Sliding Door
	
	t.Default();		// Teleport
	l.Default();		// Light definition
	
	ladder.Default();	// Ladder
	
	e_exit = EXIT_None;
	hub_exit = 0;
	s_xspeed = 0.0f;
	s_yspeed = 0.0f;
	scroll_parts = SCPT_None;
	
	failedmessage.clear();
	failed_sfx = NULL;

	use_colourmap = NULL;
	gravity = FLO_UNUSED;
	friction = FLO_UNUSED;
	viscosity = FLO_UNUSED;
	drag = FLO_UNUSED;
	ambient_sfx = sfx_None;
	activate_sfx = sfx_None;
	music = 0;
	autoline = false;
	singlesided = false;

	ef.Default();
	
	translucency = PERCENT_MAKE(100);
	appear = DEFAULT_APPEAR;    
	special_flags = LINSP_None;
	trigger_effect = 0;
	line_effect = LINEFX_NONE;
	line_parts = SCPT_None;
	sector_effect = SECTFX_None;
	portal_effect = PORTFX_None;
	slope_type = SLP_NONE;
	fx_color = RGB_MAKE(0,0,0);
}


// --> Line definition type container class

//
// linetype_container_c Constructor
//
linetype_container_c::linetype_container_c() : 
	epi::array_c(sizeof(linetype_c*))
{
	Reset();
}

//
// linetype_container_c Destructor
//
linetype_container_c::~linetype_container_c()
{
	Clear();
}

//
// linetype_container_c::CleanupObject
//
void linetype_container_c::CleanupObject(void *obj)
{
	linetype_c *l = *(linetype_c**)obj;

	if (l)
		delete l;

	return;
}

//
// linetype_c* linetype_container_c::Lookup()
//
// Looks an linetype by id, returns NULL if line can't be found.
//
linetype_c* linetype_container_c::Lookup(const int id)
{
	if (id == 0)
		return default_linetype;

	int slot = DDF_LineHashFunc(id);

	// check the cache
	if (lookup_cache[slot] &&
		lookup_cache[slot]->number == id)
	{
		return lookup_cache[slot];
	}

	epi::array_iterator_c it;

	for (it = GetTailIterator(); it.IsValid(); it--)
	{
		linetype_c *l = ITERATOR_TO_TYPE(it, linetype_c*);

		if (l->number == id)
		{
			// update the cache
			lookup_cache[slot] = l;
			return l;
		}
	}

	return NULL;
}

//
// linetype_container_c::Reset()
//
// Clears down both the data and the cache
//
void linetype_container_c::Reset()
{
	Clear();
	memset(lookup_cache, 0, sizeof(linetype_c*) * LOOKUP_CACHESIZE);
}

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
