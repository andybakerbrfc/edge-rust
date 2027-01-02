//! Builds the parts of EDGE which are still C++ (everything under `cpp/`)
//! and creates `edge.wad` and `edgeds.wad`.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Sources which are not part of the Linux build.
const EXCLUDED: &[&str] = &[
    // the old network code, which is only kept for later reference
    "cpp/src/n_bcast.cc",
    "cpp/src/n_reliable.cc",
    // for other platforms
    "cpp/epi/epi_macosx.cc",
    "cpp/epi/epi_win32.cc",
    "cpp/epi/filesystem_win32.cc",
    "cpp/src/w32_mus.cc",
    "cpp/src/w32_music.cc",
    "cpp/src/w32_net.cc",
    "cpp/src/w32_system.cc",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=cpp");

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

// The original Linux makefile used -ffast-math, here and for linking.  It is
// left out, because Rust has nothing like it: with standard floating point,
// C++ and Rust calculate the same, at every optimisation level.  See
// docs/rust-migration.md.

fn build_cpp() {
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .include("cpp")
        .opt_level(2)
        .flag("-fno-math-errno")
        // never combine a multiplication and an addition, as in Rust
        .flag("-ffp-contract=off")
        .flag("-fno-strict-aliasing")
        .define("LINUX", None)
        .define("USE_OGG", None)
        .cargo_warnings(false);

    for flag in sdl_config("--cflags") {
        build.flag(&flag);
    }
    for dir in ["ddf", "epi", "src", "timidity"] {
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
