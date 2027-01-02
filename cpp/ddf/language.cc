//----------------------------------------------------------------------------
//  EDGE Data Definition File Code (Language handling settings)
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
// Language handling Setup and Parser Code
//
// 1998/10/29 -KM- Allow cmd line selection of language.
//
// This is somewhat different to most DDF reading files. In order to read the
// language specific strings, it uses the format:
//
// <RefName>=<String>;
//
// as opposed to the normal entry, which should be:
//
// [<Refname>]
// STRING=<string>;
//
// also the file suffix is LDF (Language Def File), this is to avoid confusion with
// the oridnary DDF files. The default file is DEFAULT.LDF, which can be subbed by
// using -lang <NameOfLangFile>.
//

#include "local.h"

#include "language.h"


// Globals
language_c language;

void DDF_LanguageInit(void)
{
	// Clear any existing
	language.Clear();
}

//
// language_c Constructor
//
language_c::language_c()
{
	current = -1;
}

//
// language_c Destructor
//
language_c::~language_c()
{
	Clear();
}

//
// language_c::Clear()
//
// Clear the contents
//
void language_c::Clear()
{
	choices.Clear();
	refs.Clear();
	
	if (values)
	{
		delete [] values;
		values = NULL;
	}
	
	current = -1;
}

//
// int language_c::Find(const char* ref)
//
int language_c::Find(const char *name)
{
	if (!values || !name)
		return -1;

	// TODO Optimise search - this list is sorted in order

	for (int i = refs.GetSize()-1; i >= 0; i--)
		if (stricmp(refs[i], name) == 0)
			return i;

	return -1; // not found
}

//
// const char* language_c::GetName()
//	
// Returns the current name if idx is isvalid, can be
// NULL if the choices table has not been setup
//
const char* language_c::GetName(int idx)
{
	if (idx < 0)
		idx = current;
		
	if (idx < 0 || idx >= choices.GetSize())
		return NULL; 
	
	return choices[idx];
}

//
// bool language_c::IsValidRef()
//
bool language_c::IsValidRef(const char *refname)
{
	return (Find(refname)>=0);
}

//
// language_c::LoadLanguageChoices()
//	
void language_c::LoadLanguageChoices(epi::strlist_c& _langnames)
{
	choices.Set(_langnames);
}

//
// language_c::LoadLanguageReferences()
//
void language_c::LoadLanguageReferences(epi::strlist_c& _refs)
{
	if (values)
		delete [] values;
	
	refs.Set(_refs);
	values = new epi::strbox_c[refs.GetSize()];
	
	return;
}

//
// language_c::LoadLanguageValues()
//
void language_c::LoadLanguageValues(int lang, epi::strlist_c& _values)
{
	if (_values.GetSize() != refs.GetSize())
		return;	// FIXME!! Throw error
		
	if (lang < 0 || lang >= choices.GetSize())
		return;	// FIXME!! Throw error
		
	values[lang].Set(_values);
	
	return;
}

//
// language_c::Select() Named Select
//
bool language_c::Select(const char *name)
{
	int i, max;
	
	for(i=0, max=choices.GetSize(); i<max; i++)
	{
		if (! DDF_CompareName(name, choices[i]))
		{
			current = i;
			return true;
		}
	}
	
	// FIXME!! Throw error
	return false;
}

//
// language_c::Select() Index Select
//
bool language_c::Select(int idx)
{
	if (idx < 0 || idx >= choices.GetSize())
		return false;	// FIXME!! Throw error
		
	current = idx;
	return true;
}

//
// const char* language_c::operator[]()
//	
const char* language_c::operator[](const char *refname)
{
	int idx;
	
	idx = Find(refname);
	if (idx>=0)
	{
		if (current < 0 || current >= choices.GetSize())
			return refname;  // -AJA- preserve old behaviour
		
		char *s = values[current][idx];
		if (s != NULL)
			return s;
			
		// Look through other language definitions is one does not exist
		int i, max;
		for (i=0, max=choices.GetSize(); i<max; i++)
		{
			if (i != current)
			{
				char *s = values[i][idx];
				if (s != NULL)
					return values[i][idx];
			}
		}
	}
	
	return refname;  // -AJA- preserve old behaviour
}

/*
void language_c::Dump(void)
{
	int i,j;
	for (i=0; i<choices.GetSize(); i++)
	{
		I_Printf("Language %d is %s\n", i, choices[i]);
	}	
	I_Printf("\n");

	for (i=0; i<refs.GetSize(); i++)
	{
		I_Printf("Ref %d is %s\n", i, refs[i]);
	}

	I_Printf("\n");
	for (i=0; i<choices.GetSize(); i++)
	{
		for (j=0; j<values[i].GetSize(); j++)
			I_Printf("Value %d/%d (%s) is %s\n", i, j, refs[j], values[i][j]);
			
		I_Printf("\n");
	}	
}
*/

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
