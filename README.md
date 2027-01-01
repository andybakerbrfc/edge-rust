This is a conversion of the EDGE project to Rust.

Sound, input and rendering stay in C++. Everything else is being moved to Rust
one module at a time, without changing the gameplay.

## Layout

| Path | Contents |
|---|---|
| `src/` | Rust code |
| `crates/` | Rust crates for single topics: `edge-core` has the models of the game and the events of the simulation, `edge-boom` adds the definitions in Boom's lumps to them, `edge-lump` finds and reads lumps, `edge-ddf` parses definitions and turns them into models, `edge-rts` does the same with scripts, and `edge-parse` has what these two parsers share. `edge-bsp` has the fixed shape of a level, and `edge-bsp-gen` builds the nodes for it. `edge-coal` runs the scripts of the status bar. `edge-playsim`, `edge-renderer`, `edge-automap`, `edge-sfx` and `edge-hud` have the rest of the level, its objects and the players, as seen by the simulation, the renderer, the automap, the sound code and the status bar, see [docs/data-structures.md](docs/data-structures.md) |
| `tests/` | Unit tests, named after the file in `src/` they test, and comparisons with the original C++ |
| `cpp/` | The remaining C++ code |
| `build.rs` | Compiles `cpp/` and creates `edge.wad` and `edgeds.wad` |
| `tools/progress.py` | Adds the number of Rust and C/C++ lines in the current commit to `docs/progress.txt` |
| `data/doom/` | The standard DDF and RTS files and the status bar script (`coal_hud.ec`), packed into `edgeds.wad`, and `coal_api.ec`, packed into `edge.wad` |

The rules for new code are in [docs/coding-standards.md](docs/coding-standards.md).
A proposed architecture, not yet adopted, is described in [docs/archi-ports.md](docs/archi-ports.md).

## Building (Fedora)

    sudo dnf install cargo gcc-c++ sdl12-compat-devel glew-devel libpng-devel \
        libjpeg-turbo-devel libvorbis-devel mesa-libGL-devel python3

Copy the original `edge.wad` (version 6.1, from EDGE 1.35) to `data/edge.wad`.
It is not in the repository. Then:

    cargo build --release
    cargo test
    cargo run --release -- -iwad /path/to/DOOM.WAD

Run the game from the project root, where the build puts the final `edge.wad`
and `edgeds.wad`. The game loads `edgeds.wad` right after `edge.wad` if it
exists. Without it, the definitions and the status bar script must come from
the `-ddf` option or from other WADs.

## Checking that gameplay has not changed

`tests/gameplay.rs` plays four maps with bots and compares every tic with a
recording of the original C++ version. It needs the Doom WADs and OpenGL, but
does not open a window:

    EDGE_TEST_DOOM=/path/to/DOOM.WAD EDGE_TEST_DOOM2=/path/to/DOOM2.WAD \
        cargo test --release --test gameplay -- --ignored

Run it after every change to the engine. It uses these debugging options:

| Option | Effect |
|---|---|
| `-seed <number>` | Fixes the random numbers, so that a game can be repeated |
| `-record-state <file>` | Writes a checksum of the game state for every tic |
| `-record-tics <count>` | How many tics to record before quitting |

## Other platforms

Only Linux is supported for now. The makefiles in `cpp/` are for other
platforms: they no longer produce a working program, and are kept for their
compiler settings.
