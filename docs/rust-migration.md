# Moving EDGE to Rust

A plan for moving every component of EDGE from C++ to Rust, in an order that keeps the game playable and testable after every step.
The components, files and data structures are listed in [edge-components.md](edge-components.md).
The architecture of the Rust code is a study in [archi-ports.md](archi-ports.md). What has been adopted of it, one crate for each topic with ports and adapters, is in the [coding standards](coding-standards.md#crates).
The work of 1 January 2027, with its open questions, is in [rust-migration-20270101.md](rust-migration-20270101.md).

## Summary

- **State on 1 January 2027.** Startup, command line, main loop, random numbers, the node builder, COAL and the recording of demos are in Rust, and the engine uses them. Step 1 is done. Crates for lumps, DDF, RTS and the data of the game world exist, but the engine does not use them yet. About 140,000 lines of C and C++ remain, of 156,000 before step 1. Some of them are unused and need not be ported (step 0).
- **One problem comes first.** The gameplay tests depend on GCC's `-ffast-math`, which Rust does not have. Even a perfect port of the simulation would fail them. The C++ simulation has to be switched to standard floating point, and the reference recordings renewed, before it is ported (step 0). This is not done yet.
- **Order.** Self-contained parts first, then WAD and DDF loading, then the simulation, then everything around it, and SDL and OpenGL last.
- **Method.** Port one file at a time behind the existing function names. Keep the data layout shared with C++ until the last C++ user of a structure is gone. Only then replace pointers with safe Rust types.

## Decisions

Settled:

- **DeHackEd support has been removed** to simplify the conversion. Patches (`.deh`, `.bex` and `DEHACKED` lumps) are ignored.
- **The last lump wins** when one WAD has several with the same name and kind. In C++ the winner depends on how the sort happens to run. See [step 2](#step-2-wad-and-resources).
- **Windows and macOS** will be supported again. Their files stay until each has a working Rust replacement, see [Windows and macOS](#windows-and-macos).
- **MUS and MIDI music** must keep working. **`rustysynth` is the preferred replacement for Timidity**, so `cpp/timidity/` is not ported. It plays SoundFont files (`.sf2`) instead of GUS patches, so existing `timidity.cfg` setups will stop working. The native Windows player is kept for the Windows version.
- **Old savegames** need not load. The Rust version may use a new file format.

Still open:

| | Question | Recommendation |
|---|---|---|
| 1 | `README.md` and `src/lib.rs` say that sound, input and rendering stay in C++. This plan moves them too. | Update both when step 7 starts |
| 2 | Accept new reference recordings made with standard floating point? | Yes, see [Floating point](#floating-point). Before step 2, so that all later steps are compared with the final recordings |
| 3 | Multiplayer over a network does not work in this version. Port the disabled code? | No. Port only the tic scheduling |
| 4 | Modernise the renderer during the port? | No. Port the OpenGL 1.x calls as they are; change the design afterwards |
| 5 | Should EDGE ship a SoundFont for `rustysynth`, or must the user install one? | Decide in step 8, after comparing the size and sound of a few files |

## Floating point

The recordings in `tests/gameplay/` were made by a C++ build with `-ffast-math`. This lets GCC reorder and simplify calculations, which changes the last bits of results. It also makes the linker switch on flush-to-zero, where the CPU treats extremely small numbers as zero.

Results of the four gameplay tests with different compiler flags, using a copy of the source tree and GCC 16.2.1. They were measured before 1 January 2027, when the checksum got [more contents](#tests) and the recordings were made again with the same flags. *Current recordings* are the older ones here. With the new checksum, a difference may show at an earlier tic.

| Build | Compared with | Result |
|---|---|---|
| As now | Current recordings | 4 of 4 pass |
| No `-ffast-math` in any C++ file | Current recordings | **All 4 fail**, first at tics 811, 31, 143 and 142 (E1M8, MAP01, E1M1, MAP07) |
| No `-ffast-math` in `p_*.cc` and `m_math.cc` only | Current recordings | **All 4 fail**, at the same tics |
| No `-ffast-math` in the renderer, HUD, sound, Timidity, COAL and EPI | Current recordings | 4 of 4 pass |
| No `-ffast-math` in DDF | Current recordings | 4 of 4 pass |
| No `-ffast-math` in `e_*`, `g_*`, `rad_*`, `m_*`, `w_*` | Current recordings | 4 of 4 pass |
| Standard floating point at `-O0`, `-O2` and `-O3` | Recordings of the standard `-O2` build | 4 of 4 pass at every level |
| Standard floating point, also without flush-to-zero | The same | All 4 fail, first at tics 1,065 to 1,796 |
| Standard floating point without flush-to-zero, at `-O0`, `-O2` and `-O3` | Recordings of that build at `-O2` | 4 of 4 pass at every level |

Changing one file at a time showed a difference for `p_map.cc`, `p_action.cc`, `p_blockmap.cc` and `p_user.cc`. Eleven others, `m_math.cc` among them, made none. `p_forces`, `p_lights`, `p_switch`, `p_telept` and `p_tick` were not tried separately.

What follows from this:

- Only the simulation is sensitive. The other components can be ported against the current recordings.
- With standard floating point, results no longer depend on the optimisation level. That makes the C++ build a reliable reference for Rust, whose `f32` and `f64` follow the same rules.
- Flush-to-zero must go as well. Rust gives no guarantees when that CPU setting is changed, and the setting would silently disappear with the C++ link flag. The table was measured before `P_XYMovement` and `P_ZMovement` were changed to round very small momentum to zero. With that change, the four tests give the same results with and without flush-to-zero (see [example 5](fast-math-rust.md#example-5-momentum-that-never-reaches-zero)).

The game will differ from the original EDGE 1.35 binary in the last bits of some positions, so a long game takes a different course. The rules, speeds and probabilities stay the same.

When porting, also keep these details of the C++ code:

- `M_Sin`, `M_Cos` and `M_Tan` calculate in `double` and then round to `float`. Use `f64::sin` and so on during the port, as they call the same C library. That library differs between Linux, Windows and macOS, so results may too. Before restoring those versions, compare with the `libm` crate, which gives the same results everywhere.
- Mixed expressions are often calculated in `double` because of a constant such as `0.5` without `f`. Copy the types exactly.
- C++ converts out-of-range floats to integers in an undefined way, in practice `0x80000000`. Rust's `as` gives the nearest limit instead.
- `angle_t` arithmetic wraps, so it needs `wrapping_add` and `wrapping_sub`. The same applies to signed overflow in hashes.
- Do not use `mul_add`.
- With `-ffast-math`, GCC calculates percentages in DDF files as `f * 0.01f` instead of `f / 100.0f`. Some values, such as 5%, then differ in the last bit. Compare definitions with a C++ build without this option.

### Fast-math in Rust

See [fast-math-rust.md](fast-math-rust.md) for examples from the simulation.

Rust has no compiler option like `-ffast-math`, but it can relax single calculations. `f32` and `f64` have the methods `algebraic_add`, `algebraic_sub`, `algebraic_mul`, `algebraic_div` and `algebraic_rem`, stable since Rust 1.98. They let the compiler reorder and simplify, and unlike `-ffast-math` they stay well defined for infinity and NaN.

With Rust 1.100.1, a sum over a slice became vector code (`addps`) with `algebraic_add` and stayed one addition at a time with `+`. Likewise, `a/c + b/c` became a single division.

| Way | Reproduces the current recordings? | Use |
|---|---|---|
| `algebraic_*` methods | No. LLVM makes other choices than GCC, and they may change with the compiler version | Sound mixer and renderer, where measurements show a need |
| Writing GCC's rearranged formulas by hand | Possible in principle, by reading the machine code of `p_map`, `p_action`, `p_blockmap` and `p_user`. Tied to one GCC version and set of flags, and in places to the CPU model (`rsqrtss`) | Not recommended |
| Keeping those four files in C++ with `-ffast-math` | Yes, with the same compiler | Only as a temporary state |
| Explicit SIMD (`std::arch`) | No | Only for a proven bottleneck |

Never use `algebraic_*` in the simulation. Its results may differ between compiler versions and platforms, which is the problem that step 0 removes.

## Windows and macOS

Linux stays the only tested platform during the port, but nothing should make the others harder to restore.

- **Keep** `w32_*`, `epi_win32`, `epi_macosx`, `filesystem_win32`, `cpp/lib_win32/`, `cpp/lib_macosx/` and the makefiles as reference. Remove each one only when its replacement works on that platform.
- **Prefer portable code:** `std`, SDL and portable crates. Put the rest in `src/platform/` with one file per system, chosen by `cfg(target_os)`.
- **Already Linux-only:** the Rust startup code uses `std::os::unix` to treat file names as bytes. Windows names are UTF-16, so this needs `OsString` or `PathBuf`, or a conversion in one place.
- **Shared types:** `long` has 32 bits on 64-bit Windows and 64 bits on Linux. `fixed22_t` in `s_blit.h` is an `unsigned long`; use `u32` or `u64` in Rust as appropriate.
- **OpenGL on macOS** offers the fixed-function calls only in its old 2.1 context, which Apple has deprecated. It is enough for a direct port of the renderer.
- **Music:** `w32_mus.cc` plays MUS through the Windows `midiOut` functions. On Linux, `I_PlayNativeMusic` returns nothing and Timidity plays instead (`rustysynth` after step 8). Keep that choice as a `NativeMusic` interface with an optional implementation per system.
- **Check early.** Once the Rust parts build alone, let CI run `cargo check` for a Windows and a macOS target.

## Method

### Rules for every step

1. **Port one file at a time.** Rust exports the same function names with `#[unsafe(no_mangle)] extern "C"`, and the C++ header declares them in an `extern "C"` block. `m_random.h` and `m_argv.h` already work this way. Functions that use references, overloading, default arguments or `std::string` need a small C++ inline wrapper in the header.
2. **Translate first, improve later.** Keep function names, order of operations and structure in the first version, so that both can be read side by side. Clean up in a separate commit. The rules for names are in [coding-standards.md](coding-standards.md#names-of-translated-code).
3. **Test each file** with its own comparison test and the gameplay tests, then delete the C++ file in the same commit.
4. **Shrink the bridge.** `src/bridge.rs` declares 80 C++ functions now, 9 more than before step 1: 6 for demos, 2 for the node builder and 1 to shut down the system. A bridge function goes away when both of its sides are in Rust.

### Sharing data with C++

- **Structures** used by both sides are `#[repr(C)]`. Both sides check the size and the offset of every field at compile time, as `settings.rs` and `e_bridge.cc` already do for sizes. Current sizes are 464 bytes for `mobj_t`, 3,248 for `player_t`, 376 for `sector_t` and 144 for `line_t`.
- **Ownership.** Memory is freed by the side that allocated it. C++ must never `delete` something from Rust, or the reverse.
- **Text** stays as bytes. `epi::strent_c` contains a single `char *`, so Rust can fill such a field with a pointer to text that it keeps for the whole run.
- **Raw pointers, not references.** While C++ can reach the same object, Rust code uses `*mut T` and accesses single fields. A `&mut` to an object that C++ or a called function also changes is undefined behaviour.

### Errors, locks and threads

- **Panics** already end the program (`panic = "abort"`), which is right as long as C++ frames can be on the stack. **C++ exceptions** must not reach Rust; `Guard` in `e_bridge.cc` handles this.
- **Never hold a lock while calling C++.** The C++ code may call back into the same Rust module and wait forever. The mutex in `random.rs` is safe because it calls nothing.
- **Game state belongs to the main thread.** Only the mixer is shared with another thread, the SDL audio callback.

### Removing the pointers

The world is a graph of pointers that the simulation, renderer, savegames, scripts and sound all follow. It cannot become safe Rust while any of them is C++. After the last one is ported (step 12):

| Now | Later |
|---|---|
| Pointers to sectors, lines, sides, segs, subsectors, nodes | Index types such as `SectorId(u32)` into vectors owned by a `World` |
| Pointers to map objects, with `refcount` | `MobjId` with a generation number, so that a reference to a removed object is detected |
| `mobj_t`, `sector_t`, `line_t`, `side_t` and `player_t`, shared by the simulation, renderer, sound code and status bar | One structure for each of them, such as `Mobj`, `Robj` and `Sobj`, connected by events, see [data-structures.md](data-structures.md) |
| Linked lists through `mobj_t` | Same lists with `MobjId`. The order of `mobjlisthead` must not change |
| Pointers to definitions | Index types, or `&'static` references, as definitions never change after loading |
| Global working data (`tm_I`, `shoot_I`, `aim_I`, `sight_I`) | Local values passed as arguments |
| Function pointers in states and scripts | Enums with a `match` |
| About 1,400 global variables | Fields of a few structures passed as arguments |

## Tests

There are two kinds of tests with the whole game. Both compare a checksum of the game state after every tic:

- **Gameplay tests** (`tests/gameplay.rs`): four recordings made with the original C++ program. Each plays one minute of one standard map with bots.
- **Demos** (`tests/demos.rs`): four games played by hand on MAP01, MAP07, E2M1 and E2M8, 26,451 tics in total. They were recorded with the current program, not with the original one, so they protect against changes from now on. `-record` and `-playdemo` make and play more of them, see the [README](../README.md#demos).

The gameplay tests together run 53% of the lines of the simulation. This was measured with `gcov` before the demos existed, and what the demos add has not been measured:

| Component | Lines run | | Simulation file | Lines run |
|---|---:|---|---|---:|
| WAD and resources | 68% | | `p_bot.cc` | 90% |
| COAL virtual machine | 66% | | `p_blockmap.cc` | 86% |
| DDF definitions | 56% | | `p_user.cc` | 71% |
| **World and play simulation** | **53%** | | `p_inter.cc` | 69% |
| Renderer | 52% | | `p_map.cc` | 68% |
| HUD and automap | 38% | | `p_setup.cc` | 64% |
| COAL bindings | 36% | | `p_sight.cc` | 60% |
| Game flow and input | 27% | | `p_mobj.cc` | 58% |
| RTS scripts | 23% | | `p_enemy.cc` | 57% |
| EPI library | 16% | | `p_weapon.cc` | 49% |
| Menus and settings | 10% | | `p_maputl.cc` | 40% |
| Savegames | 3% | | `p_plane.cc` | 37% |
| Sound and music | 2% | | `p_action.cc`, `p_spec.cc` | 32% |
| Timidity | 0% | | `p_forces.cc` | 5% |
| glBSP | not measured | | `p_telept.cc` | 0% |

Of the 105 functions in `p_action.cc`, 65 never run in the gameplay tests, and neither do teleporters. Code that runs in the renderer, menus and so on is also not *checked* by these tests, which only compare the game state.

Add the following before the step that needs them. In every case the reference is recorded from the C++ code and stored in `tests/`. Unit tests follow the [coding standards](coding-standards.md#unit-tests).

| Test | Compares | For step | Status |
|---|---|---|---|
| Node builder | Output files byte by byte: GWA for a set of WADs | 1 | Done, with hashes of the files: `crates/edge-bsp-gen/tests/matches_cpp.rs` |
| COAL | Results and error messages of test scripts | 1 | Done: `crates/edge-coal/tests/matches_cpp.rs`. The bytecode was compared once, without a permanent test |
| WAD directory | Name, size, kind, order and checksum of every lump | 2 | |
| Definitions | Text dump of all DDF lists and states, for `edgeds.wad` alone and with modified DDF, TNT and Plutonia | 3 | |
| More gameplay | Longer recordings on more maps, with doors, lifts, crushers, teleporters, switches, the boss brain, extrafloors, BOOM line types and RTS scripts | 4 | Started with the four demos. Which of these they contain has not been checked |
| Checksum of more state | Movers, lights, buttons, weapon states and triggers, in addition to objects, sector heights and light, and the health, armour and ammo of players | 4 | Done, except the timers of lights and the forces. It also has keys, powers and lines |
| Savegames | Save, load, continue, and compare with an uninterrupted game, also across a hub | 6 | |
| Sound | Mixer output for fixed input | 8 | |
| Pictures | Screenshots at fixed tics, with a small tolerance | 9 | |

When the contents of the checksum change, the gameplay recordings must be made again with the original C++ program (the first commit), and the demos must be converted or recorded again. The checksum must not contain what the renderer writes, such as `MLF_Mapped`, because that depends on the size of the screen.

Game data with a restrictive licence cannot be stored in the repository. Use the existing approach of environment variables, and [Freedoom](https://freedoom.github.io/) for tests that should run anywhere.

## Steps

*Lines* are the size of the C++ files on 31 December 2026, before step 1, including headers and comments. The current sizes are in [edge-components.md](edge-components.md).

| Step | Contents | Lines | Can change gameplay | Status |
|---:|---|---:|---|---|
| 0 | Preparation | | Yes, once and on purpose | Started |
| 1 | glBSP, COAL | 15,600 | glBSP | **Done** |
| 2 | WAD and resources | 6,029 | Yes | Crate started, not in use |
| 3 | DDF definitions | 19,616 | Yes | Crate started, not in use |
| 4 | World and play simulation | 25,682 | **Yes, the most** | Data only, not in use |
| 5 | RTS scripts | 5,280 | Yes | Crate started, not in use |
| 6 | Savegames | 7,542 | After loading | State of the renderer only |
| 7 | Game flow and input, networking | 8,114 | Yes | Demos only |
| 8 | Sound and music, replacing Timidity | 13,678 (8,385 of them replaced) | No | Data of sounds only, not in use |
| 9 | Renderer | 16,454 | Hardly, see step 9 | Data only, not in use |
| 10 | HUD, automap, COAL bindings, console, menus | 14,168 | No | COAL machine in use. Data of status bar and automap only |
| 11 | Platform layer | 2,398 | Input only | |
| 12 | Remove C++, EPI and the engine core | 21,226 | No | |

### Step 0: Preparation

**Started.** Items 1 and part of 6 are done. The flags are unchanged and the unused files are still there.

1. **Done:** commit the Rust startup code and the gameplay tests, as every later step depends on them.
2. Remove `-ffast-math` from the C++ flags and from the link step in `build.rs`. `-fno-math-errno` can stay.
3. Record the four reference files again and commit them together with the change of flags, as the only behaviour change in the history. The demos in `tests/demos/` contain checksums too, and playing one stops at the first difference, so record them again as well.
4. Run the new recordings at `-O0` and `-O3` as well, to confirm that they do not depend on the optimisation level.
5. Delete the code that no platform uses: `fxp_*`, `pri_heap`, `e_splash.cc`, `r_camera`, `s_humid`, `sv_dump.cc`, `tinybsp.cc`, `unx_main.cc`, and `cpp/contrib/`. With decision 3 also `n_bcast.cc` and `n_reliable.cc`. Check for remaining `#include` lines first. Keep the Windows and macOS files.
6. Extend the gameplay tests (see [Tests](#tests)). The checksum has more contents and there are four demos. Recordings of the missing features are still needed.

**Done when** the tests pass with the new recordings at every optimisation level.

### Step 1: glBSP and COAL

**Done.** The engine uses both crates, through `src/node_builder.rs` and `src/coal.rs`, and the two C++ folders are deleted. See [Objectives 01/01/2027](rust-migration-20270101.md#status) for the result, and [Differences of step 1](rust-migration-20270101.md#differences-of-step-1) for the few cases with damaged WADs and unusual scripts which differ from C++.

These use nothing from the engine and have small interfaces (5 functions and 1), so they are the best place to settle the working method. Port them in this order.

**glBSP** (`crates/edge-bsp-gen`, was 11,532 lines). `GB_BuildNodes` in `l_glbsp.cc` is the interface to replace.
- The result affects the simulation, because it decides subsectors and the order of segs. The GWA files must be identical byte for byte.
- It is compiled without `-ffast-math` already, so exact results are possible.
- Replace linked lists by vectors with indexes, keeping the order. Compressed nodes are not ported, because EDGE never asked for them.

**COAL** (`crates/edge-coal`, was 4,068 lines). `CreateVM` returns a C++ object with virtual functions.
- Until step 10, keep a small C++ class `vm_c` that forwards to Rust. It is in `cpp/src/vm_rust.cc`.
- Replace the block allocator by vectors, and the two exceptions by `Result`.
- `powf` is used for the `^` operator. Keep calculating it in `float`.

**Done when** all output files and script results match, and the two C++ folders are deleted.

### Step 2: WAD and resources

`src/wad/`: `w_wad.cc` first, then `w_flat.cc`, `w_texture.cc`, `w_sprite.cc`, `w_model.cc`.

- **Started:** `crates/edge-lump/` reads WADs and lumps, finds lumps by name, and knows the sprites, flats, animated flats, patches, textures, palettes and levels of each WAD. It also finds the `.gwa` file with the GL nodes of a WAD, or has it built. The engine does not use it yet. Still missing: the cache, planned in [lump-cache.md](lump-cache.md), and the C interface.
- Start with reading, the directory and the cache. Port the needed parts of EPI along the way: files, directory listing, `math_md5`, `math_crc`, `path`. Use `std` for files and the crates `md5` (its results match) and `crc32fast` if its results match.
- `W_CacheLumpNum` hands out pointers that C++ keeps until `W_DoneWithLump`. Each lump must therefore stay at a fixed address (`Box<[u8]>`) with a user count. Rust callers get `Arc<[u8]>` or a guard object instead.
- Later files override earlier ones. Two lumps with the same name, file and kind compare as equal in `SortLumps`, so their order depends on the `QSORT` macro and on all other loaded files. `edge-lump` always takes the last one instead. In the main WADs of Doom, Doom II, TNT and Plutonia and the Master Levels, such lumps have the same contents, except the parts of maps, which are never found by name. For the same reason, sprites of the same name are listed with the last one first: `InstallSpriteLump` uses the first one it gets.
- `W_OpenLump` returns an `epi::file_c *`. Keep a C++ class derived from it until its last user is ported.
- WAD files are untrusted input. Check every offset and count, which the C++ code does not always do.

**Done when** the directory dump is the same for all test WADs, including those with TX markers.

### Step 3: DDF definitions

`src/ddf/`, one module per file. Port `main.cc`, `states.cc` and `types.h` first, then the small ones (`anim`, `switch`, `playlist`, `sfx`, `font`, `style`, `colormap`, `image`, `language`, `game`, `level`), then `attack`, `weapon`, `sector`, `line`, `boom` and `thing`.

- **Started:** `crates/edge-ddf/` parses the text of all 16 kinds of files with a lexer and a parser, following [this grammar](edge-ddf-bnf.md). The result is a structure with entries, fields and values. The engine does not use it yet. The typed definitions are in `crates/edge-core/`, which does not know DDF. `edge-ddf` turns the parsed text into them. This is done for all 16 kinds, with states and actions. Still missing: the last step of C++ after all files are read (`DDF_CleanUp`), which checks references and adds a few images, the generalised types of Boom, and an adapter which reads the lumps with `edge-lump`.
- **Boom lumps.** `crates/edge-boom/` adds the definitions in `ANIMATED` and `SWITCHES` to the same models, and does not depend on `edge-ddf`. The engine does not use it yet. Whoever connects the two must use the Boom lump of a WAD directly after its DDF lump of the same kind, and before the next WAD, as `W_ReadDDF` does, also with `-ddf`.
- **References are names.** In C++, a switch points to its sounds. In `edge-core`, it has the names of the sounds, and `Sound::find_all` finds them. As in C++, an unknown sound gives a warning while reading and is left out, so sounds must be read before the kinds which use them (`DefKind::ALL` has the right order).
- **Parsing changes nothing.** The parser only returns its result, which is then used to change the definitions. In C++, both happen at the same time, to save memory on the computers of 1999.
- **Order of errors.** `edge-ddf` reads a whole file before its fields are used. If a file has several mistakes, a mistake in the syntax is now reported before a wrong value further up.
- **Data.** Rust parses the text and creates `#[repr(C)]` definitions which are never freed. The C++ lists, such as `mobjtypes`, stay as thin containers that Rust fills through the bridge, so C++ code that calls `Lookup` does not change. Replace the `std::vector` in `state_group_t` first.
- **Field tables.** The C++ parsers write through byte offsets (`DDF_FIELD`). Use functions instead: `("SPEED", |t: &mut MobjType, v| t.speed = parse_float(v)?)`.
- **Actions.** DDF needs 118 functions of the simulation by name. Give them C names, and declare them in one Rust table. Later, the table entries become an `enum Action`.
- **Caches inside definitions** (`colourmap_c::cache`, `switchdef_c::cache`, `dlight_info_c::cache_data`): move them into tables in the renderer and simulation, so that definitions are constant. Resolve `mobj_strref_c` names after loading.
- **Behaviour on errors.** Warnings, limits and the effect of `-strict` and `-lax` are part of the format. Existing mods depend on them.

**Done when** the dump of all definitions is identical.

### Step 4: World and play simulation

`src/world/` for the structures and `src/play/` for the code. This is the largest risk. Port it file by file, with the gameplay tests after each one.

1. **Structures.** `crates/edge-playsim/` has `Mobj`, `Sector`, `Line` and `Player`, the later forms of `mobj_t`, `sector_t`, `line_t` and `player_t`, see [data-structures.md](data-structures.md). `crates/edge-bsp/` has the parts which never change, such as `seg_t`, `subsector_t` and `node_t`. The engine does not use them yet. Until the last C++ user is ported, declare `sector_t`, `line_t`, `side_t`, `seg_t`, `subsector_t`, `node_t`, `mobj_t` and `player_t` in Rust with layout checks. `mobj_s` inherits x, y and z from `position_c`, so they come first in memory. Keep them there: sounds use the address of an object as a `position_c *`.
2. **Maths:** `m_math.cc`, `m_bbox.cc`.
3. **Small files with few connections:** `p_forces`, `p_maputl`, `p_sight`, `p_lights`, `p_switch`, `p_telept`.
4. **Middle layer:** `p_blockmap`, `p_plane`, `p_spec`, `p_bot`, `p_inter`, `p_weapon`, `p_enemy`, `p_user`, `p_tick`.
5. **Loading:** `p_setup`.
6. **Core:** `p_map`, `p_mobj`, `p_action`. These three call each other the most and contain nearly 8,000 lines.

What to watch for:

- **Order.** The order of objects in `mobjlisthead`, the blockmap and sector lists decides who acts first. So does the number of `P_Random` calls. One call more or less changes everything after it.
- **Order of evaluation.** C++ does not define in which order function arguments are calculated; Rust goes from left to right. No line calls `P_Random` twice, but check arguments that call functions which use it.
- **Removal.** Removed objects wait in a queue until nothing refers to them. Keep this until step 12.
- **Changes while iterating.** Many loops continue after the current object has been removed. Read the next pointer at the same moment as the C++ code.
- **Shared functions in the renderer.** `R_PointInSubsector`, `R_PointToAngle`, `R_PointToDist`, `validcount` and `root_node` belong to the simulation. Move them here.

If a test fails, record the state checksum per object instead of per tic, and compare the first tic that differs.

**Done when** all gameplay tests pass and no `p_*.cc` file is left.

### Step 5: RTS scripts

`src/rts/`: `rad_pars.cc`, then `rad_act.cc`, then `rad_trig.cc`.

- **Started:** `crates/edge-rts/` parses the text into a structure with maps, triggers and commands, following [this grammar](edge-rts-bnf.md). The result is a `RadScript` of `edge-core` for each trigger, with typed properties and actions. As in step 3, parsing changes nothing. `edge-rts` does not depend on `edge-ddf`: what both need, such as comparing names and reporting mistakes, is in `crates/edge-parse/`. The engine does not use it yet. Still missing: running the scripts, the checksum of each script for savegames, and an adapter which reads the lumps with `edge-lump`.
- **Order of scripts.** `RadScriptService::load` returns scripts in the order of the files. In C++, triggers run in this order too, but `r_scripts` has the newest script first. This matters when a script is looked up by name and the name is used twice: the newest one is found.
- The function pointer and `void *` in `rts_state_t` become one enum with the data of each action, for example `Action::MoveSector { tag, value, .. }`. The 27 `s_..._t` structures become its variants.
- Savegames store the current state of a trigger as its position in the script. Give each state an index.
- Tips and menus draw through the HUD, which is still C++ here.
- **Tests.** The checksum now has the state of each script, but the gameplay recordings and the demos in `tests/demos/` have no scripts. Record some first.

**Done when** the gameplay tests with scripts pass.

### Step 6: Savegames

`src/save/`. As old files need not load, this is a rewrite rather than a port.

- Drop the field descriptions inside the file, the offset tables, the matching of old and new structures, and the XOR step. Write a header with a format version, then the data compressed with `flate2` and followed by a CRC.
- Refuse files with another version, with a clear message. The menu must show old files as unusable instead of failing.
- Use one list of fields per structure for both reading and writing, so that they cannot disagree.
- Load in two passes: create all elements, then resolve references by index. Store definitions and images by name.
- Keep the checksums of the definitions and maps (`crc_check_t`), to warn when the WAD or DDF files have changed.
- **Hubs use the same code** to remember visited levels. Players are not restored in that case.
- **Identifiers:** save the `MobjId` of each object, and check every reference when loading. Objects and the renderer already do this. Players (`mobj`, `attacker`), scripts and sectors are still missing, see [data-structures.md](data-structures.md#identifiers-in-savegames).
- **If the part of the renderer is missing or damaged,** show a warning with `warn!` and continue without it. If the part of the simulation is damaged, loading fails. Skins and lights must then come from the definitions, as for new objects: `MobjStore::loaded` does not send them.
- **Two parts:** the state of the simulation, and that of the renderer (`RendererState`). Neither contains data of the other, see [data-structures.md](data-structures.md#state-of-the-renderer).
- The `sv_*.cc` files remain the best list of what has to be saved. Go through them field by field.

**Done when** a game continued from a save, or returning to a hub level, has the same checksums as the C++ version doing the same.

### Step 7: Game flow, input and networking

`src/game/`: `n_network.cc`, `g_game.cc`, `e_player.cc`, `e_input.cc`, `f_interm.cc`, `f_finale.cc`.

- With this step the whole tic, from player command to checksum, runs in Rust.
- `gameaction`, `gamestate` and `players[]` become fields of one `Game` structure. Exported functions serve the remaining C++ code.
- The joystick curve in `e_input.cc` uses `powf`. This affects input only, not recorded games.
- Port only the tic scheduling from `n_network.cc`. The old code for demos was removed long ago, so there is nothing to port for them. New code in `crates/edge-demo/`, connected by `src/demo.rs`, records and plays demos for tests. It reads and replaces the commands of the players through the bridge, which goes away with this step.

**Done when** the gameplay tests pass without any C++ in the tic, apart from calls to sound, drawing and menus.

### Step 8: Sound and music, replacing Timidity

`src/audio/`: `s_blit.cc`, `s_cache.cc`, `s_sound.cc`, `s_music.cc`, `s_ogg.cc`, then a `rustysynth` player instead of `s_timid.cc` and `timidity/`. `w32_mus.cc` follows when the Windows version is restored.

- **Started:** `crates/edge-sfx/` has `Sobj`, an object which makes a sound, with its position. It follows the events of the simulation. The engine does not use it yet. Choosing and mixing the channels is missing.
- **The simulation chooses between the variants of a sound** with `M_Random`, and the event names the chosen one, see [data-structures.md](data-structures.md#sounds). Keep this until the comparison with C++ is complete, because bots use the same random numbers.
- The mixer state goes into one `Mutex<Mixer>` that the audio callback locks. It replaces `I_LockAudio`.
- Playing sounds hold a pointer to the position of an object, which is dangerous when the object is removed. Copy the position into the mixer once per tic, and stop using pointers. `Sobj` has such a copy, updated by events.
- Read WAV with the ported loader, since it supports ADPCM. For OGG use `lewton`; its output may differ slightly from libvorbis.
- **MUS** is the format of the original Doom music, so it is needed on every platform. `mus_2_midi.cc` converts it to MIDI, which `rustysynth` needs as well. Port it, and check that it gives identical MIDI files.
- **MIDI: `rustysynth`** (MIT licence, pure Rust, so the same on every platform). It fills a buffer with samples, which goes to the existing music queue. `s_timid.cc` is the only file that calls Timidity, so the change is limited to this file and its setting (`timidity_quiet` in `edge.cfg`, *Timidity Factor* in the menu), which becomes a volume setting or goes away.
- **SoundFont.** `rustysynth` has no instruments of its own. Look for an `.sf2` file given by the user, then in the game directory, then in the system directories. Without one, continue without MIDI music and say so in the log. Fedora has a suitable file under the MIT licence in `fluid-soundfont-gm`. Whether EDGE ships one is [still open](#decisions).
- **Try it first.** Play the Doom and Doom II music through `rustysynth` before deleting `cpp/timidity/`. It has not been tested with EDGE yet. The music will sound different from Timidity, because the instruments are different.

**Done when** the mixer test matches, and effects and all music types have been checked by ear.

### Step 9: Renderer

`src/render/`: images first (`r_image`, `r_doomtex`, `r_texgl`, `r_colormap`), then `r_units`, `r_occlude`, `r_misc`, `r_shader`, `r_sky`, `r_md2`, `r_things`, `r_render`, then effects and wipes.

- **Started:** `crates/edge-renderer/` has `Robj`, `Rsector`, `Rline` and `Rplayer`, what the renderer needs to know of the world, and `RendererState` for savegames. They follow the events of the simulation. The engine does not use them yet, and nothing is drawn.
- **OpenGL.** The code uses 62 OpenGL functions, nearly all from version 1.x. Create the bindings with `gl_generator` for the *compatibility* profile. `glow` does not offer `glBegin` and the matrix stack.
- **Libraries.** `png`, `jpeg-decoder` and a small ported Targa reader. JPEG screenshots also need an encoder. Port `image_hq2x.cc` by script, as it is almost entirely a table of cases.
- **Images are shared.** Surfaces, HUD and menus hold `image_c *`. Keep their addresses fixed until step 12.
- **Influence on gameplay.** The simulation reads a few things from here, such as `r_zoomfov`, sky heights and image lookups. The wipe uses `M_Random`, which bots and some effects of the simulation use too. Keep the number of calls the same until the comparison with C++ is complete, see question 26 in [rust-migration-20270101.md](rust-migration-20270101.md#random-numbers).
- **Hovering things.** `GetHoverDZ` uses the memory address of an object. Use the `index` of its `MobjId` instead, spread over the whole circle with a multiplication. Otherwise, objects with neighbouring numbers move together.
- After the port, the drawing lists (`drawsub_c`, `drawfloor_t`, `drawthing_t`) can become vectors that are cleared each frame.

**Done when** screenshots match within the tolerance and speed has not dropped noticeably.

### Step 10: HUD, automap, console and menus

`src/ui/`: `hu_*`, `am_map.cc`, `vm_*`, `con_*`, `m_menu.cc`, `m_option.cc`, `m_netgame.cc`, `m_misc.cc`, `m_cheat.cc`.

- **Started:** `crates/edge-hud/` has `HudPlayer`, what the status bar needs to know of a player. The engine does not use it yet.
- The automap is a layer of its own. `crates/edge-automap/` has its data and decides what is shown. Drawing and keys are missing.
- The 93 native COAL functions are registered directly with the Rust VM in `crates/edge-coal/`. The C++ class `vm_c` from step 1 goes away.
- `cvar_c` holds one value in three forms. Keep that, as the results of converting text to numbers are visible to users. All cvars go into one table.
- `defaults[]` and the option menus store addresses of global variables. Use functions that read and write a field of `bridge_settings_t`.
- `edge.cfg` must stay compatible.
- The network menus are only needed for bot matches.

**Done when** all menus have been tried, and an existing `edge.cfg` is read and written unchanged.

### Step 11: Platform layer

`src/platform/`, following [Windows and macOS](#windows-and-macos): `i_video.cc`, `i_ctrl.cc`, `i_sound.cc`, `unx_system.cc`, `unx_music.cc`.

- Everything that uses SDL has to change at once, because two SDL versions should not share a program. The code calls 35 SDL functions.
- Replace SDL 1.2 by the `sdl3` or `sdl2` crate. SDL 1.2 programs here already run through `sdl12-compat`, so the present behaviour is that of a newer SDL. `sdl2` (0.39) has been in use longer, `sdl3` (0.24) is the version that SDL itself develops. I recommend `sdl3`, after a short trial of window, OpenGL compatibility context, relative mouse and audio callback.
- Key codes differ between SDL versions. `edge.cfg` stores EDGE's own codes, so only the translation in `i_ctrl.cc` changes.
- Text input for the console needs SDL text events instead of the old `SDL_EnableUNICODE`.
- `SDL_VIDEODRIVER=offscreen`, which the gameplay tests use, must still work.

**Done when** keyboard, mouse, joystick, screen modes and sound have been checked by hand on a real machine.

### Step 12: Remove the C++ code

1. Port `e_statehash.cc`, keeping the checksums identical, so that the recordings stay valid to the end.
2. Delete what is left of EPI. It is not ported as a component: most of it is replaced by `std`, and the useful parts move with their users.

   | EPI | Replacement |
   |---|---|
   | `array_c`, `strlist_c`, `strbox_c`, `bytearray_c`, `strent_c` | `Vec`, `Vec<u8>`, `String` |
   | `file_c`, `filesystem`, `path`, `timestamp` | `std::fs`, `std::io::Read + Seek`, `src/path.rs` |
   | `math_vector`, `math_bbox`, `math_matrix`, `math_color`, `math_angle` | Small Rust types, only what is used |
   | `math_md5`, `math_crc` | Step 2 |
   | `image_*` | Step 9 |
   | `sound_*`, `mus_2_midi` | Step 8 |
   | `math_random`, `mersenne_twist`, `fxp_*`, `pri_heap` | Check for users, otherwise drop |

3. Delete the engine core (`e_bridge.cc`, `e_display.cc`, `z_zone.cc`), `src/bridge.rs` and the rest of `cpp/`, except Windows and macOS files that have no replacement yet. Move those to `reference/`.
4. Reduce `build.rs` to creating `edge.wad` and `edgeds.wad`, and write that part in Rust instead of Python. Remove the `cc` and `links` entries from `Cargo.toml`.
5. Replace the pointers in the world as described in [Removing the pointers](#removing-the-pointers), with the gameplay tests after each change.
6. Remove `#[repr(C)]`, `no_mangle` and the remaining `unsafe`, except for OpenGL.

**Done when** `cargo build` needs no C++ compiler and all tests still pass with the recordings from step 0.

## Crates

Versions as published on 31 December 2026. Each is optional: a small amount of ported code may be better than a dependency.

| Purpose | Crate | Version |
|---|---|---|
| Zlib | `flate2` | 1.2.0 |
| PNG | `png` | 0.18.1 |
| JPEG reading | `jpeg-decoder` | 0.3.2 |
| JPEG writing (screenshots) | `jpeg-encoder` | 0.7.1 |
| Checksums | `md5` (in use), `crc32fast` | 0.8.1 / 1.5.6 |
| OGG Vorbis | `lewton` | 0.10.2 |
| MIDI music, preferred replacement for Timidity | `rustysynth` | 1.3.8 |
| OpenGL bindings | `gl_generator` | 0.14.0 |
| Window, input, sound | `sdl3` or `sdl2` | 0.24.0 / 0.39.0 |

## Main risks

| Risk | What to do |
|---|---|
| The port plays differently because of floating point | Step 0, then exact types and order of operations |
| Differences outside the tested maps are not noticed | More recordings before step 4, not after |
| Data layout differs between C++ and Rust | Compile-time checks of size and offsets on both sides |
| Undefined behaviour in the C++ code happens to work today | Run the C++ tests once with `-fsanitize=address,undefined` before step 4, and fix what it finds in C++ first |
| Undefined behaviour from overlapping references in Rust | Raw pointers while data is shared. Run unit tests with Miri where no C++ is involved |
| The work stops halfway | Every step leaves a complete, playable game. Good places to stop are after steps 3, 7 and 10 |
