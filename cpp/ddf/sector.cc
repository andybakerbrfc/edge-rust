//----------------------------------------------------------------------------
//  EDGE Data Definition File Code (Sectors)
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
//
// Sector Setup and Parser Code
//
// -KM- 1998/09/27 Written.

#include "local.h"

#include "line.h"


#define DDF_SectHashFunc(x)  (((x) + LOOKUP_CACHESIZE) % LOOKUP_CACHESIZE)


sectortype_container_c sectortypes; 	// <-- User-defined

static sectortype_c *default_sector;


//
// DDF_SectorInit
//
void DDF_SectorInit(void)
{
	sectortypes.Reset();
	
	default_sector = new sectortype_c;
	default_sector->number = 0;
}


//----------------------------------------------------------------------------


// --> Sector type definition class

//
// sectortype_c Constructor
//
sectortype_c::sectortype_c() : number(0)
{
	Default();
}

//
// sectortype_c Destructor
//
sectortype_c::~sectortype_c()
{
}

//
// sectortype_c::Default()
//
void sectortype_c::Default()
{
	secret = false;
	hub = false;

	gravity = GRAVITY;
	friction = FRICTION;
	viscosity = VISCOSITY;
	drag = DRAG;
	
	f.Default(movplanedef_c::DEFAULT_FloorSect);
	c.Default(movplanedef_c::DEFAULT_CeilingSect);

	l.Default();

	damage.Default(damage_c::DEFAULT_Sector);
	
	special_flags = SECSP_None;
	e_exit = EXIT_None;
	use_colourmap = NULL;
	ambient_sfx = NULL;
	splash_sfx = NULL;

	appear = DEFAULT_APPEAR;

	push_speed = 0.0f;
	push_zspeed = 0.0f;

	push_angle = 0;
}


// --> Sector definition type container class

//
// sectortype_container_c Constructor
//
sectortype_container_c::sectortype_container_c() : 
	epi::array_c(sizeof(sectortype_c*))
{
	Reset();
}

//
// sectortype_container_c Destructor
//
sectortype_container_c::~sectortype_container_c()
{
	Clear();
}

//
// sectortype_container_c::CleanupObject
//
void sectortype_container_c::CleanupObject(void *obj)
{
	sectortype_c *s = *(sectortype_c**)obj;

	if (s)
		delete s;

	return;
}

//
// Looks an linetype by id, returns NULL if line can't be found.
//
sectortype_c *sectortype_container_c::Lookup(const int id)
{
	if (id == 0)
		return default_sector;

	int slot = DDF_SectHashFunc(id);

	// check the cache
	if (lookup_cache[slot] &&
		lookup_cache[slot]->number == id)
	{
		return lookup_cache[slot];
	}	

	epi::array_iterator_c it;

	for (it = GetTailIterator(); it.IsValid(); it--)
	{
		sectortype_c *s = ITERATOR_TO_TYPE(it, sectortype_c*);

		if (s->number == id)
		{
			// update the cache
			lookup_cache[slot] = s;
			return s;
		}
	}

	return NULL;
}

//
// sectortype_container_c::Reset()
//
// Clears down both the data and the cache
//
void sectortype_container_c::Reset()
{
	Clear();
	memset(lookup_cache, 0, sizeof(sectortype_c*) * LOOKUP_CACHESIZE);
}

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
