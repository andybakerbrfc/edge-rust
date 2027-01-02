# Moving EDGE to Rust

A plan for moving every component of EDGE from C++ to Rust, in an order that keeps the game playable and testable after every step.
The components, files and data structures are listed in [edge-components.md](edge-components.md).
The architecture of the Rust code is a study in [archi-ports.md](archi-ports.md). What has been adopted of it, one crate for each topic with ports and adapters, is in the [coding standards](coding-standards.md#crates).
The work of 1 and 2 January 2027, with its open questions, is in [rust-migration-20270101.md](rust-migration-20270101.md).

## Summary

- **State on 2 January 2027.** Startup, command line, main loop, random numbers, the node builder, COAL, the recording of demos, the reading of WADs, the definitions in DDF, the scripts in RTS and **the whole play simulation** are in Rust, and the engine uses them. Steps 0, 1, 3 and 4 are done, step 5 except for tips and menus, and the first part of step 2. Crates for the data of the game world exist, but the engine does not use them yet. The current number of lines is in [edge-components.md](edge-components.md).
- **Floating point.** The gameplay tests depended on GCC's `-ffast-math`, which Rust does not have. The C++ code now uses standard floating point, and the reference recordings are renewed (step 0). Rust code can therefore give exactly the same results.
- **Order.** Self-contained parts first, then WAD and DDF loading, then the simulation, then everything around it, and SDL and OpenGL last.
- **Method.** Port one file at a time behind the existing function names. Keep the data layout shared with C++ until the last C++ user of a structure is gone. Only then replace pointers with safe Rust types.

## Decisions

Settled:

- **DeHackEd support has been removed** to simplify the conversion. Patches (`.deh`, `.bex` and `DEHACKED` lumps) are ignored.
- **The last lump wins** when one WAD has several with the same name and kind. In C++ the winner depends on how the sort happens to run. See [step 2](#step-2-wad-and-resources).
- **Windows and macOS** will be supported again. Their files stay until each has a working Rust replacement, see [Windows and macOS](#windows-and-macos).
- **MUS and MIDI music** must keep working. **`rustysynth` is the preferred replacement for Timidity**, so `cpp/timidity/` is not ported. It plays SoundFont files (`.sf2`) instead of GUS patches, so existing `timidity.cfg` setups will stop working. The native Windows player is kept for the Windows version.
- **Old savegames** need not load. The Rust version may use a new file format.
- **The new recordings** made with standard floating point are accepted, see [Floating point](#floating-point).
- **The old network code** (`n_bcast.*`, `n_reliable.*`) is kept for later reference, but not compiled.
- **Each topic is a crate** in `crates/`, as the [coding standards](coding-standards.md#crates) say. Only code which connects a crate to C++ goes into `src/`.

Still open:

| | Question | Recommendation |
|---|---|---|
| 1 | `README.md` and `src/lib.rs` say that sound, input and rendering stay in C++. This plan moves them too. | Update both when step 7 starts |
| 3 | Multiplayer over a network does not work in this version. Port the disabled code? | No. Port only the tic scheduling |
| 4 | Modernise the renderer during the port? | No. Port the OpenGL 1.x calls as they are; change the design afterwards |
| 5 | Should EDGE ship a SoundFont for `rustysynth`, or must the user install one? | Decide in step 8, after comparing the size and sound of a few files |

## Floating point

**Done in step 0:** `build.rs` no longer uses `-ffast-math`, and the recordings are new. This section explains why.

The first recordings in `tests/gameplay/` were made by a C++ build with `-ffast-math`. This lets GCC reorder and simplify calculations, which changes the last bits of results. It also makes the linker switch on flush-to-zero, where the CPU treats extremely small numbers as zero.

Results of the four gameplay tests with different compiler flags, using a copy of the source tree and GCC 16.2.1. They were measured before step 0. *Current recordings* and *as now* mean those with `-ffast-math`.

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

- Only the simulation is sensitive.
- With standard floating point, results no longer depend on the optimisation level. That makes the C++ build a reliable reference for Rust, whose `f32` and `f64` follow the same rules.
- Flush-to-zero must go as well. Rust gives no guarantees when that CPU setting is changed, and the setting would silently disappear with the C++ link flag. The table was measured before `P_XYMovement` and `P_ZMovement` were changed to round very small momentum to zero. With that change, the four tests give the same results with and without flush-to-zero (see [example 5](fast-math-rust.md#example-5-momentum-that-never-reaches-zero)).

`build.rs` also has `-ffp-contract=off`: GCC must not combine a multiplication and an addition, because Rust does not do so either. On the CPUs which EDGE is built for now, this changes nothing.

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

| Way | Reproduces the recordings with `-ffast-math`? | Use |
|---|---|---|
| `algebraic_*` methods | No. LLVM makes other choices than GCC, and they may change with the compiler version | Sound mixer and renderer, where measurements show a need |
| Writing GCC's rearranged formulas by hand | Possible in principle, by reading the machine code of `p_map`, `p_action`, `p_blockmap` and `p_user`. Tied to one GCC version and set of flags, and in places to the CPU model (`rsqrtss`) | Not recommended |
| Keeping those four files in C++ with `-ffast-math` | Yes, with the same compiler | Only as a temporary state |
| Explicit SIMD (`std::arch`) | No | Only for a proven bottleneck |

Never use `algebraic_*` in the simulation. Its results may differ between compiler versions and platforms, which is the problem that step 0 removes.

## Windows and macOS

Linux stays the only tested platform during the port, but nothing should make the others harder to restore.

- **Keep** `w32_*`, `epi_win32`, `epi_macosx`, `filesystem_win32`, `cpp/lib_win32/`, `cpp/lib_macosx/` and the makefiles as reference. Remove each one only when its replacement works on that platform.
- **Prefer portable code:** `std`, SDL and portable crates. Put the rest in one crate with one file per system, chosen by `cfg(target_os)`.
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
4. **Shrink the bridge.** `cpp/src/e_bridge.cc` and `e_bridge_ddf.cc` have 107 functions for Rust now: 33 create definitions, and 40 are for the simulation and the scripts. They find definitions, create C++ objects such as players, and read `std::vector` and options, until these are in Rust too. A bridge function goes away when both of its sides are in Rust.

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

- **Gameplay tests** (`tests/gameplay.rs`): fifteen recordings made with an early C++ program, built with standard floating point. Each plays one or two minutes of one map with bots. Eight are maps of Doom and Doom II. Two more use other options: nightmare with items that come back, and deathmatch with infighting. One is E1M1 with the DDF files and the script in `tests/gameplay/features/`, which use what only mods have. The last four are changed copies of E1M1, with forces, with the teleporters of Boom, with a second floor, and in the format of Hexen. The test makes these maps from the WAD of the user, so that the repository does not contain them.
- **Demos** (`tests/demos.rs`): four games played by hand on MAP01, MAP07, E2M1 and E2M8, 26,451 tics in total. They were recorded with the current program, not with the original one, so they protect against changes from now on. Their checksums were calculated again after the change of floating point. The commands stayed the same, so the game now takes another course: on E2M8 the player no longer reaches the exit. `-record` and `-playdemo` make and play more of them, see the [README](../README.md#demos).

The gameplay tests together run 70% of the lines of the simulation, and 73% with the demos. Before step 0 they ran 54%. All levels of Doom, Doom II, TNT and Plutonia together would give 74%. The numbers for the simulation and scripts were measured with `gcov` on 1 January 2027, before the last six recordings and before step 4 began. The simulation files are those of C++, which are now in Rust. The others were measured with the first four recordings only:

| Component | Lines run | | Simulation file | Lines run |
|---|---:|---|---|---:|
| WAD and resources | 68% | | `p_bot.cc` | 94% |
| | | | `p_blockmap.cc`, `p_map.cc` | 86% |
| DDF definitions | 56% | | `p_inter.cc` | 80% |
| **World and play simulation** | **70%** | | `p_user.cc` | 77% |
| Renderer | 52% | | `p_enemy.cc` | 75% |
| HUD and automap | 38% | | `p_action.cc` | 72% |
| COAL bindings | 36% | | `p_weapon.cc` | 71% |
| Game flow and input | 27% | | `p_mobj.cc` | 70% |
| RTS scripts | 47% | | `p_sight.cc` | 67% |
| EPI library | 16% | | `p_setup.cc` | 66% |
| Menus and settings | 10% | | `p_spec.cc` | 57% |
| Savegames | 3% | | `p_lights.cc` | 55% |
| Sound and music | 2% | | `p_telept.cc` | 53% |
| Timidity | 0% | | `p_maputl.cc`, `p_plane.cc` | 51% |
| | | | `p_switch.cc`, `p_forces.cc` | 48%, 33% |

Of the 105 functions in `p_action.cc`, 14 never run in the gameplay tests. Before step 0, there were 65. Missing are mostly sliding doors, the donut, the parts of the boss brain after its death, Hexen maps and older formats of GL nodes.

**A test which passes proves nothing about code it does not reach.** So after moving a file, plant a mistake in each of its parts, and check that a test fails. This is how three of the recordings came about: without them, wrong forces, teleporters to lines and extrafloors were not noticed. Code that runs in the renderer, menus and so on is also not *checked* by these tests, which only compare the game state.

Add the following before the step that needs them. In every case the reference is recorded from the C++ code and stored in `tests/`. Unit tests follow the [coding standards](coding-standards.md#unit-tests).

| Test | Compares | For step | Status |
|---|---|---|---|
| Node builder | Output files byte by byte: GWA for a set of WADs | 1 | Done, with hashes of the files: `crates/edge-bsp-gen/tests/matches_cpp.rs` |
| COAL | Results and error messages of test scripts | 1 | Done: `crates/edge-coal/tests/matches_cpp.rs`. The bytecode was compared once, without a permanent test |
| WAD directory | Name, size, kind, order and checksum of every lump | 2 | Not made. Instead, all levels of the four games, the messages at startup and 90 pictures were compared with the C++ version, see [step 2](#step-2-wad-and-resources) |
| Definitions | Text dump of all DDF lists and states, for `edgeds.wad` alone and with modified DDF, TNT and Plutonia | 3 | |
| More gameplay | Longer recordings on more maps, with doors, lifts, crushers, teleporters, switches, the boss brain, extrafloors, BOOM line types and RTS scripts | 4 | Done for teleporters, the boss brain, forces, extrafloors, RTS scripts and many actions of DDF. Still missing: see above |
| Checksum of more state | Movers, lights, buttons, weapon states and triggers, in addition to objects, sector heights and light, and the health, armour and ammo of players | 4 | Done, except the timers of lights and the forces. It also has keys, powers and lines |
| Savegames | Save, load, continue, and compare with an uninterrupted game, also across a hub | 6 | Compared by hand with the early C++ program: 8 levels, with and without bots. No permanent test yet, and no hubs |
| Sound | Mixer output for fixed input | 8 | |
| Pictures | Screenshots at fixed tics, with a small tolerance | 9 | |

When the contents of the checksum change, the gameplay recordings must be made again with an early C++ program, commit `e863ec9` with the compiler flags of the current `build.rs` (see [tools/compare](../tools/compare/README.md#the-original-c-version)), and the demos must be converted or recorded again. The checksum must not contain what the renderer writes, such as `MLF_Mapped`, because that depends on the size of the screen.

Game data with a restrictive licence cannot be stored in the repository. Use the existing approach of environment variables, and [Freedoom](https://freedoom.github.io/) for tests that should run anywhere.

## Steps

*Lines* are the size of the C++ files on 31 December 2026, before step 1, including headers and comments. The current sizes are in [edge-components.md](edge-components.md).

| Step | Contents | Lines | Can change gameplay | Status |
|---:|---|---:|---|---|
| 0 | Preparation | | Yes, once and on purpose | **Done**, see its open points |
| 1 | glBSP, COAL | 15,600 | glBSP | **Done** |
| 2 | WAD and resources | 6,029 | Yes | `w_wad.cc` is done and in use. The other four files are not started |
| 3 | DDF definitions | 19,616 | Yes | **Done** and in use. The C++ lists are filled from Rust |
| 4 | World and play simulation | 25,682 | **Yes, the most** | **Done** and in use, see [what is left](#left-for-later) |
| 5 | RTS scripts | 5,280 | Yes | **Done** and in use, except tips and menus, which draw through the HUD |
| 6 | Savegames | 7,542 | After loading | State of the renderer only |
| 7 | Game flow and input, networking | 8,114 | Yes | Demos only |
| 8 | Sound and music, replacing Timidity | 13,678 (8,385 of them replaced) | No | Data of sounds only, not in use |
| 9 | Renderer | 16,454 | Hardly, see step 9 | Data only, not in use |
| 10 | HUD, automap, COAL bindings, console, menus | 14,168 | No | COAL machine in use. Data of status bar and automap only |
| 11 | Platform layer | 2,398 | Input only | |
| 12 | Remove C++, EPI and the engine core | 21,226 | No | |

### Step 0: Preparation

**Done.**

1. **Done:** commit the Rust startup code and the gameplay tests, as every later step depends on them.
2. **Done:** remove `-ffast-math` from the C++ flags and from the link step in `build.rs`. `-fno-math-errno` stays, and `-ffp-contract=off` is new.
3. **Done:** record the four reference files again and commit them together with the change of flags, as the only behaviour change in the history. The early C++ program and the current one give the same recordings. The demos have the same commands as before, with new checksums.
4. **Done:** run the new recordings at `-O0` and `-O3` as well, to confirm that they do not depend on the optimisation level. They are the same, also with flush-to-zero.
5. **Done:** delete the code that no platform uses: `fxp_*`, `pri_heap`, `e_splash.cc`, `r_camera`, `s_humid`, `sv_dump.cc`, `tinybsp.cc`, `unx_main.cc`, and `cpp/contrib/`. `n_bcast.cc` and `n_reliable.cc` stay for reference, but are not compiled. Check for remaining `#include` lines first. Keep the Windows and macOS files.
6. **Done as far as possible with little work:** extend the gameplay tests (see [Tests](#tests)). There are eleven more recordings. In addition, all levels of Doom, Doom II, TNT and Plutonia were played once with the early and the current program. All 132 recordings are the same. TNT MAP30 stops both programs, see [bug 38](observed-bugs.md#38-a-bot-without-a-weapon-can-crash-the-program).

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

`crates/edge-lump/` and `src/w_wad.rs`: `w_wad.cc` first, then `w_flat.cc`, `w_texture.cc`, `w_sprite.cc`, `w_model.cc`.

- **Done: `w_wad.cc`.** `crates/edge-lump/` reads WADs and lumps, finds lumps by name, and knows the sprites, flats, animated flats, patches, textures, palettes and levels of each WAD. It also finds the `.gwa` file with the GL nodes of a WAD, or has it built. The engine uses it through `src/w_wad.rs`. The result of the work on the cache is in [lump-cache.md](lump-cache.md#result).
- **Still in C++:** `w_wad.cc` has 168 of its 1,977 lines left. They need types of C++: the reading of COAL, and `W_OpenLump`. They move with their users in steps 8, 9 and 10.
- **Compared with C++:** the game state on all levels of the four games, the messages at startup, and about 90 pictures of 8 levels. The pictures differ only in the face on the status bar, which also changes from one run to the next in the old version.
- **Next:** `w_flat.cc`, `w_texture.cc`, `w_sprite.cc` and `w_model.cc`. They mostly fill lists of `image_c`, which belongs to the renderer, so they could also wait for step 9.
- Later files override earlier ones. Two lumps with the same name, file and kind compare as equal in `SortLumps`, so their order depends on the `QSORT` macro and on all other loaded files. `edge-lump` always takes the last one instead. In the main WADs of Doom, Doom II, TNT and Plutonia and the Master Levels, such lumps have the same contents, except the parts of maps, which are never found by name. For the same reason, sprites of the same name are listed with the last one first: `InstallSpriteLump` uses the first one it gets.
- `W_OpenLump` returns an `epi::file_c *`. It reads the lump in the cache now, without a copy.
- WAD files are untrusted input. Check every offset and count, which the C++ code does not always do.

**Done when** the directory dump is the same for all test WADs, including those with TX markers.

### Step 3: DDF definitions

**Done.** `crates/edge-ddf/` and `crates/edge-boom/`, connected by `src/w_ddf.rs` and `src/def_export.rs`.

- `crates/edge-ddf/` parses the text of all 16 kinds of files with a lexer and a parser, following [this grammar](edge-ddf-bnf.md). The result is a structure with entries, fields and values. The typed definitions are in `crates/edge-core/`, which does not know DDF. `edge-ddf` turns the parsed text into them. This is done for all 16 kinds, with states and actions. `DefCompletionService` does the last step of C++ after all files are read (`DDF_CleanUp`): it checks references, and adds default names and a few images.
- **Boom lumps.** `crates/edge-boom/` adds the definitions in `ANIMATED` and `SWITCHES` to the same models, and does not depend on `edge-ddf`. `src/w_ddf.rs` connects the two: it uses the Boom lump of a WAD directly after its DDF lump of the same kind, and before the next WAD, also with `-ddf`.
- **References are names.** In C++, a switch points to its sounds. In `edge-core`, it has the names of the sounds, and `Sound::find_all` finds them. As in C++, an unknown sound gives a warning while reading and is left out, so sounds must be read before the kinds which use them (`DefKind::ALL` has the right order).
- **Parsing changes nothing.** The parser only returns its result, which is then used to change the definitions. In C++, both happen at the same time, to save memory on the computers of 1999.
- **Order of errors.** `edge-ddf` reads a whole file before its fields are used. If a file has several mistakes, a mistake in the syntax is now reported before a wrong value further up.
- **Data.** The C++ lists, such as `mobjtypes`, stay, so C++ code that calls `Lookup` does not change. After reading everything, `src/def_export.rs` creates a C++ object for each definition through `cpp/src/e_bridge_ddf.cc`, and fills its fields directly (`#[repr(C)]` structures in `src/play/ddf/`). C++ owns these objects.
- **States** have the same numbers in C++ and Rust plus one, because state 0 is `S_NULL` in C++.
- **Actions.** In `edge-core`, the action of a state is an enum with its argument. `src/def_export/states.rs` finds the function of `src/play/` for it.
- **Left in `cpp/ddf/`:** 9,419 of 19,616 lines: the structures with their default values, the functions which find a definition, and the generalised types of Boom (`boom.cc`). They go when no C++ code needs the definitions.
- **Caches inside definitions** (`colourmap_c::cache`, `switchdef_c::cache`, `dlight_info_c::cache_data`): move them into tables in the renderer and simulation, so that definitions are constant. Resolve `mobj_strref_c` names after loading.
- **Behaviour on errors.** Warnings, limits and the effect of `-strict` and `-lax` are part of the format. Existing mods depend on them.

**Done:** the dump of all definitions is identical, see [what was tested](rust-migration-20270101.md#what-was-tested-after-0730). The script for it is in `tools/compare/`.

### Step 4: World and play simulation

`src/play/` for the structures and the code. This is the largest risk. It was ported file by file, with the gameplay tests after each one.

**Done.** The engine uses these files, and no `p_*.cc` is left:

| C++ file, now deleted | In Rust | Notes |
|---|---|---|
| `m_math.cc`, `m_bbox.cc` | `src/m_math.rs`, `src/m_bbox.rs` | 200 million results compared with C++, the same in every bit |
| `p_forces.cc` | `src/play/p_forces.rs` | |
| `p_lights.cc` | `src/play/p_lights.rs` | Savegames use `light_count` and `light_at` |
| `p_switch.cc` | `src/play/p_switch.rs` | Savegames and the checksum use `button_count` and `button_at` |
| `p_telept.cc` | `src/play/p_telept.rs` | |
| `p_tick.cc` | `src/play/p_tick.rs` | The ticker still calls much C++ |
| `p_sight.cc` | `src/play/p_sight.rs` | Without the global variables of C++ |
| `p_maputl.cc` | `src/play/p_maputl.rs` | Four functions which were not called are left out |
| `p_blockmap.cc` | `src/play/p_blockmap.rs` | Sorts with `std_sort.rs`, which gives equal elements the same order as `std::sort` |
| `p_plane.cc` | `src/play/p_plane.rs` | Savegames use `active_plane_count`, `active_slider_count` and similar functions |
| `p_spec.cc` | `src/play/p_spec.rs` | |
| `p_bot.cc` | `src/play/p_bot.rs` | |
| `p_inter.cc` | `src/play/p_inter.rs` | |
| `p_weapon.cc` | `src/play/p_weapon.rs` | |
| `p_enemy.cc` | `src/play/p_enemy.rs` | |
| `p_user.cc` | `src/play/p_user.rs` | |
| `p_map.cc` | `src/play/p_map.rs` | The list `spechit` is in Rust |
| `p_mobj.cc` | `src/play/p_mobj.rs` | C++ still creates the objects. The methods `mobj_t::Set...` for C++ are in `e_bridge.cc` |
| `p_action.cc` | `src/play/p_action.rs` | |
| `p_setup.cc` | `src/play/p_setup.rs` | Has the arrays of the level, such as `sectors`. Checks every index in a level |
| A part of `r_misc.cc` | `src/play/r_misc.rs` | `R_PointInSubsector`, `R_PointToAngle`, `R_PointToDist`, `R_PointGetProps`, `validcount` and `root_node`. The rest of the file is still C++ |

### Left for later

- **Heights of the sky.** `R_ComputeSkyHeights` is still C++, in `r_sky.cc`. It writes to sectors.
- **Clean-up.** The code is a translation, with raw pointers and C names. The new architecture follows in step 12.
- **Tests.** Several parts are not checked by any test, see [What was tested](rust-migration-20270101.md#what-was-tested-in-the-morning).
- **The crates** `edge-playsim` and `edge-bsp` are not used yet.

### How a file was moved

The next steps can use the same way.

- **Structures** are in `src/play/r_defs.rs`, `p_mobj.rs` and `e_player.rs`, and those of DDF in `src/play/ddf/`. Their comments stay in the C++ headers until no C++ code uses them. `layout!` in Rust and `cpp/src/rust_layout.cc` and `rust_layout_ddf.cc` in C++ check the same size and offsets, and the constants which both sides know.
- **Functions** keep their names. The header declares them with `extern "C"`, also those which Rust calls in C++. Some `.cc` files repeat a declaration instead of including the header: the linker finds these. `src/play/cpp.rs` lists all 78 functions and 24 variables of C++ which the simulation still uses.
- **No references to shared objects.** Code in `src/play/` uses `(*mo).x` with a raw pointer, and no `&mut` which lives while another function can change the same object. The optimiser relies on references, so such a mistake may only show in a release build. Run the unit tests in both: `cargo test --test play` and `cargo test --release --test play`.
- **Lists which C++ needs,** such as the active lights, are in Rust and have functions to read them.

1. **Structures** (**done** for `#[repr(C)]`). `crates/edge-playsim/` has `Mobj`, `Sector`, `Line` and `Player`, the later forms of `mobj_t`, `sector_t`, `line_t` and `player_t`, see [data-structures.md](data-structures.md). `crates/edge-bsp/` has the parts which never change, such as `seg_t`, `subsector_t` and `node_t`. The engine does not use them yet. Until the last C++ user is ported, declare `sector_t`, `line_t`, `side_t`, `seg_t`, `subsector_t`, `node_t`, `mobj_t` and `player_t` in Rust with layout checks. `mobj_s` inherits x, y and z from `position_c`, so they come first in memory. Keep them there: sounds use the address of an object as a `position_c *`.
2. **Maths** (**done**): `m_math.cc`, `m_bbox.cc`.
3. **Small files with few connections** (**done**): `p_forces`, `p_maputl`, `p_sight`, `p_lights`, `p_switch`, `p_telept`.
4. **Middle layer** (**done**): `p_blockmap`, `p_plane`, `p_spec`, `p_bot`, `p_inter`, `p_weapon`, `p_enemy`, `p_user`, `p_tick`.
5. **Loading** (**done**): `p_setup`.
6. **Core** (**done**): `p_map`, `p_mobj`, `p_action`. These three call each other the most and contain nearly 8,000 lines.

What to watch for:

- **Order.** The order of objects in `mobjlisthead`, the blockmap and sector lists decides who acts first. So does the number of `P_Random` calls. One call more or less changes everything after it.
- **Order of evaluation.** C++ does not define in which order function arguments are calculated; Rust goes from left to right. No line calls `P_Random` twice, but check arguments that call functions which use it.
- **Removal.** Removed objects wait in a queue until nothing refers to them. Keep this until step 12.
- **Changes while iterating.** Many loops continue after the current object has been removed. Read the next pointer at the same moment as the C++ code.
- **Shared functions in the renderer.** `R_PointInSubsector`, `R_PointToAngle`, `R_PointToDist`, `validcount` and `root_node` belong to the simulation. They were moved here.

If a test fails, record the state checksum per object instead of per tic, and compare the first tic that differs.

**Done when** all gameplay tests pass and no `p_*.cc` file is left.

### Step 5: RTS scripts

`crates/edge-rts/`, connected in `src/`: `rad_pars.cc`, then `rad_act.cc`, then `rad_trig.cc`.

- **Reading: done.** `crates/edge-rts/` parses the text into a structure with maps, triggers and commands, following [this grammar](edge-rts-bnf.md). The result is a `RadScript` of `edge-core` for each trigger, with typed properties and actions. As in step 3, parsing changes nothing. `edge-rts` does not depend on `edge-ddf`: what both need, such as comparing names and reporting mistakes, is in `crates/edge-parse/`. `src/w_rts.rs` gives it the files and lumps.
- **Data.** As in step 3, `src/script_export.rs` copies the scripts into the structures of `rad_defs.h`, because savegames and menus in C++ use them. It also calculates the checksum of each script for savegames. Rust owns these objects, and C++ only reads them.
- **Running: done.** `src/play/rad_trig.rs` runs the triggers, and `src/play/rad_act.rs` has the actions which change the game.
- **Left in C++:** 612 lines in `rad_trig.cc` and `rad_act.cc`, for tips and menus. They draw through the HUD, and move with step 10.
- **Order of scripts.** `RadScriptService::load` returns scripts in the order of the files. In C++, triggers run in this order too, but `r_scripts` has the newest script first. This matters when a script is looked up by name and the name is used twice: the newest one is found.
- **Tags of `WAIT_UNTIL_DEAD`.** Each one gets its own tag, from 70000 on, in the order of reading. Scripts which a later one replaces also count, as in C++.
- **Later,** with the new architecture: the function pointer and `void *` in `rts_state_t` are already an enum in `edge-core`. When savegames and menus are in Rust, the simulation can use it directly, and the 27 `s_..._t` structures go away.
- Savegames store the current state of a trigger as its position in the script. Give each state an index.
- **Tests.** The checksum has the state of each script. Six levels have standard scripts in `rscript.rts`: E1M8, E2M8, E3M8, E4M6, E4M8 and MAP07. The recording `features` has one with many commands. Other comparisons are described in [what was tested](rust-migration-20270101.md#what-was-tested-in-step-5).

**Done when** the gameplay tests with scripts pass. They do. Tips and menus are left.

### Step 6: Savegames

A new crate for savegames. As old files need not load, this is a rewrite rather than a port.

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

A new crate for the game flow: `n_network.cc`, `g_game.cc`, `e_player.cc`, `e_input.cc`, `f_interm.cc`, `f_finale.cc`.

- With this step the whole tic, from player command to checksum, runs in Rust.
- `gameaction`, `gamestate` and `players[]` become fields of one `Game` structure. Exported functions serve the remaining C++ code.
- The joystick curve in `e_input.cc` uses `powf`. This affects input only, not recorded games.
- Port only the tic scheduling from `n_network.cc`. The old code for demos was removed long ago, so there is nothing to port for them. New code in `crates/edge-demo/`, connected by `src/demo.rs`, records and plays demos for tests. It reads and replaces the commands of the players through the bridge, which goes away with this step.

**Done when** the gameplay tests pass without any C++ in the tic, apart from calls to sound, drawing and menus.

### Step 8: Sound and music, replacing Timidity

`crates/edge-sfx/` and its adapters: `s_blit.cc`, `s_cache.cc`, `s_sound.cc`, `s_music.cc`, `s_ogg.cc`, then a `rustysynth` player instead of `s_timid.cc` and `timidity/`. `w32_mus.cc` follows when the Windows version is restored.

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

`crates/edge-renderer/`: images first (`r_image`, `r_doomtex`, `r_texgl`, `r_colormap`), then `r_units`, `r_occlude`, `r_misc`, `r_shader`, `r_sky`, `r_md2`, `r_things`, `r_render`, then effects and wipes.

- **Started:** `crates/edge-renderer/` has `Robj`, `Rsector`, `Rline` and `Rplayer`, what the renderer needs to know of the world, and `RendererState` for savegames. They follow the events of the simulation. The engine does not use them yet, and nothing is drawn.
- **OpenGL.** The code uses 62 OpenGL functions, nearly all from version 1.x. Create the bindings with `gl_generator` for the *compatibility* profile. `glow` does not offer `glBegin` and the matrix stack.
- **Libraries.** `png`, `jpeg-decoder` and a small ported Targa reader. JPEG screenshots also need an encoder. Port `image_hq2x.cc` by script, as it is almost entirely a table of cases.
- **Images are shared.** Surfaces, HUD and menus hold `image_c *`. Keep their addresses fixed until step 12.
- **Influence on gameplay.** The simulation reads a few things from here, such as `r_zoomfov`, sky heights and image lookups. The wipe uses `M_Random`, which bots and some effects of the simulation use too. Keep the number of calls the same until the comparison with C++ is complete, see question 26 in [rust-migration-20270101.md](rust-migration-20270101.md#random-numbers).
- **Hovering things.** `GetHoverDZ` uses the memory address of an object. Use the `index` of its `MobjId` instead, spread over the whole circle with a multiplication. Otherwise, objects with neighbouring numbers move together.
- After the port, the drawing lists (`drawsub_c`, `drawfloor_t`, `drawthing_t`) can become vectors that are cleared each frame.

**Done when** screenshots match within the tolerance and speed has not dropped noticeably.

### Step 10: HUD, automap, console and menus

`crates/edge-hud/`, `crates/edge-automap/`, and new crates for the console and the menus: `hu_*`, `am_map.cc`, `vm_*`, `con_*`, `m_menu.cc`, `m_option.cc`, `m_netgame.cc`, `m_misc.cc`, `m_cheat.cc`.

- **Started:** `crates/edge-hud/` has `HudPlayer`, what the status bar needs to know of a player. The engine does not use it yet.
- The automap is a layer of its own. `crates/edge-automap/` has its data and decides what is shown. Drawing and keys are missing.
- The 93 native COAL functions are registered directly with the Rust VM in `crates/edge-coal/`. The C++ class `vm_c` from step 1 goes away.
- `cvar_c` holds one value in three forms. Keep that, as the results of converting text to numbers are visible to users. All cvars go into one table.
- `defaults[]` and the option menus store addresses of global variables. Use functions that read and write a field of `bridge_settings_t`.
- `edge.cfg` must stay compatible.
- The network menus are only needed for bot matches.

**Done when** all menus have been tried, and an existing `edge.cfg` is read and written unchanged.

### Step 11: Platform layer

A crate for the platform layer, following [Windows and macOS](#windows-and-macos): `i_video.cc`, `i_ctrl.cc`, `i_sound.cc`, `unx_system.cc`, `unx_music.cc`.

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
| The port plays differently because of floating point | Step 0 (done), then exact types and order of operations |
| Differences outside the tested maps are not noticed | More recordings before step 4, not after |
| Data layout differs between C++ and Rust | Compile-time checks of size and offsets on both sides |
| Undefined behaviour in the C++ code happens to work today | Run the C++ tests once with `-fsanitize=address,undefined` before step 4, and fix what it finds in C++ first. Not done: `libasan` and `libubsan` are not installed here. Runs with freed memory filled with other values gave the same results |
| Undefined behaviour from overlapping references in Rust | Raw pointers while data is shared. Run unit tests with Miri where no C++ is involved |
| The work stops halfway | Every step leaves a complete, playable game. Good places to stop are after steps 3, 7 and 10 |
