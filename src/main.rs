use std::ffi::{CString, c_char, c_int};
use std::os::unix::ffi::OsStringExt;

// Links the Rust functions which the C++ code calls.
use edge as _;

unsafe extern "C" {
    /// Runs the game (cpp/src/i_main.cc).
    fn edge_main(argc: c_int, argv: *mut *mut c_char) -> c_int;
}

fn main() {
    // The engine keeps pointers to its arguments, so they are never freed.
    let mut argv: Vec<*mut c_char> = std::env::args_os()
        .map(|arg| CString::new(arg.into_vec()).unwrap().into_raw())
        .collect();
    let argc = argv.len() as c_int;
    argv.push(std::ptr::null_mut());

    // SAFETY: argv holds argc valid C strings plus the terminating NULL,
    // and is leaked so that it outlives every use.
    let status = unsafe { edge_main(argc, argv.leak().as_mut_ptr()) };
    std::process::exit(status);
}
