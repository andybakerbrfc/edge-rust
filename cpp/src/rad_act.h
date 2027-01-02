//----------------------------------------------------------------------------
//  Radius Trigger action defs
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

#ifndef __RAD_ACT_H__
#define __RAD_ACT_H__

//
//  ACTIONS
//

// src/script_export.rs uses these
extern "C" {

void RAD_ActTip(rad_trigger_t *R, void *param);
void RAD_ActTipProps(rad_trigger_t *R, void *param);


void RAD_ActShowMenu(rad_trigger_t *R, void *param);
void RAD_ActMenuStyle(rad_trigger_t *R, void *param);

} // extern "C"

#endif  /*__RAD_ACT_H__*/

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
