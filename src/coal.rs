//! Lets the C++ code use the crate `edge-coal`, until the status bar moves to Rust.
//!
//! The C++ side is the class `vm_c` in `cpp/src/vm_rust.cc`.

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr;

use edge_coal::domain::{FunctionId, ScriptError};
use edge_coal::service::{BytecodeScriptService, NativeCall, ScriptService};

/// Runs a function of the game.  The parameters are `vm_c` of C++, the C++ function, the
/// call and the number of arguments.  Returns false if the script must stop.
type Trampoline =
    extern "C" fn(vm: *mut c_void, function: *const c_void, &mut NativeCall, c_int) -> bool;

// SAFETY, for all functions below: only `vm_rust.cc` uses them.  It gives every pointer back
// as it was, strings end with a zero, and a call is only used while it runs.

#[unsafe(no_mangle)]
pub extern "C" fn coal_create() -> Box<BytecodeScriptService> {
    Box::default()
}

#[unsafe(no_mangle)]
pub extern "C" fn coal_destroy(_: Box<BytecodeScriptService>) {}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn coal_add_native_function(
    service: &mut BytecodeScriptService,
    name: *const c_char,
    trampoline: Trampoline,
    vm: *mut c_void,
    function: *const c_void,
) {
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let native = move |call: &mut NativeCall| {
        let count = call.argument_count() as c_int;
        if trampoline(vm, function, call, count) { Ok(()) } else { Err(ScriptError::Run) }
    };
    service.add_native_function(&name, Box::new(native));
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn coal_compile(
    service: &mut BytecodeScriptService,
    text: *const c_char,
    file_name: *const c_char,
) -> bool {
    let (text, file_name) = unsafe { (CStr::from_ptr(text), CStr::from_ptr(file_name)) };
    service.compile(text.to_bytes(), &file_name.to_string_lossy()).is_ok()
}

/// Returns zero if there is no such function.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn coal_find_function(
    service: &BytecodeScriptService,
    name: *const c_char,
) -> c_int {
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    service.find_function(&name).map_or(0, |id| id.0 as c_int)
}

#[unsafe(no_mangle)]
pub extern "C" fn coal_execute(service: &mut BytecodeScriptService, function: c_int) -> bool {
    service.execute(FunctionId(function.max(0) as usize)).is_ok()
}

/// Returns null if the script declared the function without this parameter.
#[unsafe(no_mangle)]
pub extern "C" fn coal_parameter(call: &NativeCall, p: c_int) -> *const f64 {
    call.values(p as usize).map_or(ptr::null(), <[f64]>::as_ptr)
}

/// Returns null if the script declared the function without this parameter.
#[unsafe(no_mangle)]
pub extern "C" fn coal_parameter_text(call: &NativeCall, p: c_int) -> *const c_char {
    call.text(p as usize).map_or(ptr::null(), CStr::as_ptr)
}

#[unsafe(no_mangle)]
pub extern "C" fn coal_return_float(call: &mut NativeCall, value: f64) {
    call.return_number(value);
}

#[unsafe(no_mangle)]
pub extern "C" fn coal_return_vector(call: &mut NativeCall, value: &[f64; 3]) {
    call.return_vector(*value);
}

/// `length` is the number of bytes, or negative for the whole string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn coal_return_text(
    call: &mut NativeCall,
    text: *const c_char,
    length: c_int,
) {
    let text = unsafe { CStr::from_ptr(text) }.to_bytes();
    let length = usize::try_from(length).unwrap_or(text.len());
    call.return_text(&text[..length.min(text.len())]);
}
