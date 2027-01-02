//------------------------------------------------------------------------
//  COAL General Stuff
//------------------------------------------------------------------------
//
//  Copyright (c) 2006-2009  The EDGE Team.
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
//------------------------------------------------------------------------


#ifndef __VM_RUST_H__
#define __VM_RUST_H__

// Implemented in Rust: see crates/edge-coal and src/coal.rs

namespace coal
{

class vm_c;

typedef void (*native_func_t)(vm_c *vm, int argc);

class vm_c
{
public:
	vm_c();
	~vm_c();

	void AddNativeFunction(const char *name, native_func_t func);

	bool CompileFile(const char *buffer, const char *filename);

	enum { NOT_FOUND = 0 };

	int FindFunction(const char *name);

	// returns zero if successful
	int Execute(int func_id);

	// these are only for native functions
	const double * AccessParam(int p);
	const char   * AccessParamString(int p);

	void ReturnFloat(double f);
	void ReturnVector(const double *v);
	void ReturnString(const char *s, int len=-1);

private:
	void *service;

	// the native function which is running
	void *call;

	static bool CallNative(void *vm, native_func_t func, void *call, int argc);

	vm_c(const vm_c&);
	vm_c& operator= (const vm_c&);
};

} // namespace coal

#endif // __VM_RUST_H__

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
