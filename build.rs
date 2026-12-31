//! Builds the parts of EDGE which are still C++ (everything under `cpp/`)
//! and creates `edge.wad` and `edgeds.wad`.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Sources which are not part of the Linux build: other platforms, and old
/// code which the original makefiles did not compile either.
const EXCLUDED: &[&str] = &[
    "cpp/coal/burner.cc",
    "cpp/epi/epi_macosx.cc",
    "cpp/epi/epi_win32.cc",
    "cpp/epi/filesystem_win32.cc",
    "cpp/epi/fxp_bbox.cc",
    "cpp/epi/fxp_fixed.cc",
    "cpp/epi/fxp_vector.cc",
    "cpp/epi/pri_heap.cc",
    "cpp/src/e_splash.cc",
    "cpp/src/r_camera.cc",
    "cpp/src/s_humid.cc",
    "cpp/src/sv_dump.cc",
    "cpp/src/tinybsp.cc",
    "cpp/src/unx_main.cc",
    "cpp/src/w32_mus.cc",
    "cpp/src/w32_music.cc",
    "cpp/src/w32_net.cc",
    "cpp/src/w32_system.cc",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=cpp");

    build_glbsp();
    build_cpp();

    for lib in [
        "GL", "GLEW", "png", "jpeg", "z", "vorbisfile", "vorbis", "ogg",
    ] {
        println!("cargo:rustc-link-lib={lib}");
    }
    sdl_config("--libs")
        .iter()
        .filter_map(|arg| arg.strip_prefix("-l"))
        .for_each(|lib| println!("cargo:rustc-link-lib={lib}"));

    // The original link step used -ffast-math, which also makes the CPU
    // flush denormal floats to zero.  Gameplay must not change, so keep it.
    println!("cargo:rustc-link-arg-bins=-ffast-math");

    build_wads();
}

/// All files in `dir` with the extension `ext`, minus the excluded ones.
fn sources(dir: &str, ext: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("cannot read {dir}: {e}"))
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|e| e == ext))
        .filter(|path| !EXCLUDED.iter().any(|x| Path::new(x) == path))
        .collect();
    files.sort();
    files
}

fn sdl_config(arg: &str) -> Vec<String> {
    let output = Command::new("sdl-config")
        .arg(arg)
        .output()
        .expect("cannot run sdl-config (on Fedora: dnf install sdl12-compat-devel)");
    assert!(output.status.success(), "sdl-config {arg} failed");
    String::from_utf8(output.stdout)
        .unwrap()
        .split_whitespace()
        .map(str::to_owned)
        .collect()
}

// The optimisation levels and floating point flags below are those of the
// original Linux makefile.  They are fixed, rather than following the Cargo
// profile, so that debug and release builds play identically.

fn build_glbsp() {
    cc::Build::new()
        .files(sources("cpp/glbsp/src", "c"))
        .opt_level(1)
        .flag("-fno-strict-aliasing")
        .define("GLBSP_PLUGIN", None)
        .define("INLINE_G", "inline")
        .cargo_warnings(false)
        .compile("edge_glbsp");
}

fn build_cpp() {
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .include("cpp")
        .opt_level(2)
        .flag("-ffast-math")
        .flag("-fno-strict-aliasing")
        .define("LINUX", None)
        .define("USE_OGG", None)
        .define("DEH_EDGE_PLUGIN", None)
        .cargo_warnings(false);

    for flag in sdl_config("--cflags") {
        build.flag(&flag);
    }
    for dir in ["coal", "ddf", "deh_edge", "epi", "src", "timidity"] {
        build.files(sources(&format!("cpp/{dir}"), "cc"));
    }
    build.compile("edge_cpp");
}

/// The engine looks for these WADs in the current directory, so they are
/// written to the project root (where `cargo run` starts) and not to OUT_DIR.
fn build_wads() {
    println!("cargo:rerun-if-changed=data/doom");
    println!("cargo:rerun-if-changed=data/mkewad.py");
    println!("cargo:rerun-if-changed=data/edge.wad");

    if !Path::new("data/edge.wad").exists() {
        println!(
            "cargo:warning=data/edge.wad is missing: copy the original EDGE.WAD 6.1 there, \
             or the game will not start"
        );
        return;
    }
    let status = Command::new("python3")
        .args(["data/mkewad.py", "data/edge.wad", "data/doom"])
        .args(["edge.wad", "edgeds.wad"])
        .status()
        .expect("cannot run python3");
    assert!(status.success(), "data/mkewad.py failed");
}
