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


#include "i_defs.h"

#include "vm_rust.h"

extern "C" {

typedef bool (*coal_trampoline_t)(void *vm, coal::native_func_t func, void *call, int argc);

void *coal_create(void);
void  coal_destroy(void *service);

void coal_add_native_function(void *service, const char *name,
		coal_trampoline_t trampoline, void *vm, coal::native_func_t func);
bool coal_compile(void *service, const char *text, const char *file_name);
int  coal_find_function(const void *service, const char *name);
bool coal_execute(void *service, int function);

const double *coal_parameter(const void *call, int p);
const char   *coal_parameter_text(const void *call, int p);

void coal_return_float(void *call, double value);
void coal_return_vector(void *call, const double *value);
void coal_return_text(void *call, const char *text, int length);

} // extern "C"


namespace coal
{

// stops a native function.  It never reaches the Rust code.
class exec_error_x { };


vm_c::vm_c() : service(coal_create()), call(NULL)
{ }

vm_c::~vm_c()
{
	coal_destroy(service);
}


bool vm_c::CallNative(void *vm, native_func_t func, void *call, int argc)
{
	vm_c *self = (vm_c *) vm;

	self->call = call;

	try
	{
		func(self, argc);
	}
	catch (exec_error_x)
	{
		self->call = NULL;
		return false;
	}
	catch (...)
	{
		I_Error("Unexpected internal failure occurred!\n");
	}

	self->call = NULL;
	return true;
}

void vm_c::AddNativeFunction(const char *name, native_func_t func)
{
	coal_add_native_function(service, name, CallNative, this, func);
}


bool vm_c::CompileFile(const char *buffer, const char *filename)
{
	return coal_compile(service, buffer, filename);
}

int vm_c::FindFunction(const char *name)
{
	return coal_find_function(service, name);
}

int vm_c::Execute(int func_id)
{
	return coal_execute(service, func_id) ? 0 : 9;
}


const double * vm_c::AccessParam(int p)
{
	const double *value = coal_parameter(call, p);

	if (! value)
		throw exec_error_x();

	return value;
}

const char * vm_c::AccessParamString(int p)
{
	const char *value = coal_parameter_text(call, p);

	if (! value)
		throw exec_error_x();

	return value;
}


void vm_c::ReturnFloat(double f)
{
	coal_return_float(call, f);
}

void vm_c::ReturnVector(const double *v)
{
	coal_return_vector(call, v);
}

void vm_c::ReturnString(const char *s, int len)
{
	coal_return_text(call, s, len);
}

} // namespace coal

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
