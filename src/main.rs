use std::os::unix::ffi::OsStringExt;

// The C++ version (`i_main.cc`) also did this on Windows:
// -AJA- give us a proper name in the Task Manager
//       (SDL_RegisterApp)
// -AJA- change current dir to match executable
//       (win32_exe_path, from epi::GetExecutablePath)
// -ACB- 2005/11/26 We don't do on LINUX since we assume the
//                  executable is globally installed

fn main() {
    // Run EDGE. it never returns
    edge::engine::E_Main(std::env::args_os().map(OsStringExt::into_vec).collect());
}
