This is a conversion of the EDGE project to Rust.

Sound, input and rendering stay in C++. Everything else is being moved to Rust
one module at a time, without changing the gameplay.

## Layout

| Path | Contents |
|---|---|
| `src/` | Rust code, with unit tests inside each module |
| `tests/` | Integration tests, including comparisons with the original C++ |
| `cpp/` | The remaining C++ code |
| `build.rs` | Compiles `cpp/` and creates `edge.wad` |
| `data/doom/` | The standard DDF, RTS and COAL files, packed into `edge.wad` |

## Building (Fedora)

    sudo dnf install cargo gcc-c++ sdl12-compat-devel glew-devel libpng-devel \
        libjpeg-turbo-devel libvorbis-devel mesa-libGL-devel python3

Copy the original `edge.wad` (version 6.1, from EDGE 1.35) to `data/edge.wad`.
It is not in the repository. Then:

    cargo build --release
    cargo test
    cargo run --release -- -iwad /path/to/DOOM.WAD

Run the game from the project root, where the build puts the final `edge.wad`.

Only Linux is supported for now. The makefiles in `cpp/` are for other
platforms: they no longer produce a working program, and are kept for their
compiler settings.
