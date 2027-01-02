# Moving EDGE to Rust - Objectives 01/01/2027

* DDF parsing and models for Fonts, styles, colourmaps, images, languages, games, levels
* DDF parsing and models for Attacks, weapons, sectors, lines, things
* Models for states/actions
* Skip boom generalisations as someting to add later
* RTS typing replacing the 17 properties and 49 actions which are still plain text. These go in edge-core.

* EDGE was developped on top of an engine that for memory efficiency reasons shares a lot of data between the playsim and rendering. As pointers are no
longer an options, the opportunity here is to separate out and simplify some data structures. This requires: 
  * The key structure is mobj_t in the playsim and the p_* files. Identify the values used only in the playsim and document in docs/data-structures. 
  * Create a new structure called Mobj (the shortened name plays hommage to the original C) in a crate called edge-playsim with the data required in the playsim.
  * Create a new structure called Robj (render object) in a crate called edge-renderer with the data required in the rendering of a object.
  * Create a new structure called Sobj (sound object) in a crate called edge-sfx with the data required in the sound effect of a object.
  * Sounds started and stop need be created via events
  * Changes that impact the Robj from the playsim must also be funneled through events.

* Step 1 of the [original plan](rust-migration.md#step-1-glbsp-and-coal):
  * Move glBSP, which builds the GL nodes, to the crate edge-bsp-gen. The GWA files must be identical.
  * Move COAL, the script language of the status bar, to the crate edge-coal. The results of scripts must be identical.
  * Use both in the engine, and delete the two C++ folders.

* Demo recording for test purposes. Demo recording was taken out in a previous release, so this functionality no longer exists. However in order to create a basis for testing the rust conversion, a demo recording mode is needed. The requirements:
  * Player actions are recorded for each tick.
  * The hash state of the gameplay is stored after each tick.
  * The level name and gameplay options are stored in the header.
  * The user must specify the level name on entry aswell as the output format.
  * The demo recording *and* the game exist when the initial level is exited.
  * Menu/console actions can be ignored.   

## Status

All items are done, except the Boom generalisations, which are skipped as planned. The engine uses `edge-bsp-gen`, `edge-coal`, `edge-demo`, `edge-lump`, `edge-ddf`, `edge-boom`, `edge-rts` and `edge-parse`, and the definitions and scripts of `edge-core`. It does not use the other new crates yet.

The work continued in the evening and in the morning of 2 January with the next steps of the plan, see [Hand-off](#hand-off).

| Item | Result |
|---|---|
| DDF | `edge-ddf` turns all 16 kinds of files into models of `edge-core`, with states and actions |
| RTS | `edge-rts` returns typed properties and actions, which are in `edge-core` |
| `mobj_t` | The use of each field is documented in [data-structures.md](data-structures.md) |
| `Mobj`, `Robj`, `Sobj` | In `edge-playsim`, `edge-renderer` and `edge-sfx`. These contain only the objects, not the simulation, the renderer or the mixer |
| Events | `GameEvent` in `edge-core`. Only methods which create an event can change what others see, for objects, sectors, lines and players |
| `sector_t` | `Sector` and `Rsector`, with extrafloors, surfaces and the height of the sky |
| `line_t`, `side_t` | `Line` and `Rline`, with sliding doors |
| `player_t` | `Player`, `Rplayer`, and `HudPlayer` in the new crate `edge-hud` for the status bar |
| Shape of the level | `Bsp` in the new crate `edge-bsp`. It can only be read |
| Automap | `AutomapLevel` and `AutomapView` in the new crate `edge-automap`. Drawing is still missing |
| State for savegames | `RendererState` in `edge-renderer` |
| glBSP | `edge-bsp-gen`, called through `src/node_builder.rs`. Only what EDGE uses was ported: not the BLOCKMAP, REJECT, normal nodes and compressed nodes |
| COAL | `edge-coal`, called through `src/coal.rs` and the small C++ class `vm_c` in `cpp/src/vm_rust.cc`, which stays until step 10 |
| Demos | `edge-demo`, called through `src/demo.rs`, records them with `-record` and plays them with `-playdemo`, see the [README](../README.md#demos). The crate reads and writes text and binary files |
| Checksum of the game | Now also has the weapons, keys and powers of players, the lines and what they move, and the scripts. The gameplay tests have new recordings, made with the original C++ program |
| C++ folders | `cpp/glbsp` and `cpp/coal` are deleted. Their authors, history and notes are in the `docs` folders of the two crates |

`sector_t`, `line_t` and `player_t` were added after question 6, the shape of the level, the automap and the state for savegames after questions 4, 15, 16 and 18. As for `Mobj`, they contain only the data, not the code that moves floors, lights and weapons.

40 new bugs of the C++ code are in [observed-bugs.md](observed-bugs.md), numbers 13 to 52. Numbers 30 to 36 are from step 1, number 37 was found with demos, 38 to 41 in the evening, and 42 to 52 in the morning of 2 January.

### Differences of step 1

These do not occur with the WADs and scripts of the games:

- **Damaged WADs.** A lump with a negative position counts as missing. C++ read whatever came next in the file.
- **Errors when writing the GWA file** end the program with a message. In C++ they were only warnings.
- **Variables without a value** in COAL scripts can contain another number than in C++, where it was the address of a text.
- **Memory for texts.** A COAL script stops with an error when the texts it makes in one run need more than 256 MB. C++ had no limit: it finished one random script which needed over 400 MB, and crashed on texts which grew without end. **Decided:** this difference is tolerable. The original Doom ran in 8 MB, so 256 MB is already more than enough.
- **Messages.** Errors in COAL scripts have `ERROR:` in front. `debug.txt` has more details about the nodes.

## Hand-off

State on 2 January 2027 at 10:00. **Nothing is committed.** The whole play simulation, the reading of definitions, and the scripts are in Rust now. All tests passed at the end, see [the evening](#what-was-tested-in-the-evening), [the morning](#what-was-tested-in-the-morning), [after 07:30](#what-was-tested-after-0730) and [step 5](#what-was-tested-in-step-5).

**Next:** answer the [open questions](#morning-of-2-january), and commit. Then step 6 of the plan, the savegames. The rest of step 2 waits for step 9 (question 41), and the tips and menus of step 5 for step 10.

| Step of the [plan](rust-migration.md#steps) | Result |
|---|---|
| 0: Preparation | **Done** |
| 2: WAD and resources | `w_wad.cc` is done: the engine reads WADs with `edge-lump`. `w_flat.cc`, `w_texture.cc`, `w_sprite.cc` and `w_model.cc` are still C++ |
| 3: DDF definitions | **Done.** The engine reads all definitions with `edge-ddf` and `edge-boom` (`src/w_ddf.rs`). `src/def_export.rs` then copies them into the C++ lists, because C++ and the simulation still use those. The parsers in `cpp/ddf/` are deleted. See [step 3](rust-migration.md#step-3-ddf-definitions) |
| 4: World and play simulation | **Done.** No `p_*.cc` file is left. The last 12 files were moved in the morning: `p_blockmap`, `p_plane`, `p_spec`, `p_bot`, `p_inter`, `p_weapon`, `p_enemy`, `p_user`, `p_map`, `p_mobj`, `p_action` and `p_setup`. The functions of `r_misc.cc` which the simulation needs moved too. See [step 4](rust-migration.md#step-4-world-and-play-simulation) |
| 5: RTS scripts | **Done,** except tips and menus. The engine reads scripts with `edge-rts` (`src/w_rts.rs`), `src/script_export.rs` copies them into the structures of C++, and `src/play/rad_trig.rs` and `rad_act.rs` run them. `rad_pars.cc` is deleted. See [step 5](rust-migration.md#step-5-rts-scripts) |

### Commits

The plan wants the change of floating point in a commit of its own. These files belong together:

| Commit | Files |
|---|---|
| 1. Standard floating point | `build.rs` (the flags), `tests/gameplay.rs` and `tests/demos.rs` with their recordings |
| 2. Unused files | The deleted files `fxp_*`, `pri_heap.*`, `e_splash.cc`, `r_camera.*`, `s_humid.*`, `sv_dump.cc`, `tinybsp.cc`, `unx_main.cc` and `cpp/contrib/`, the list `EXCLUDED` in `build.rs`, `con_con.cc`, `sv_main.h` |
| 3. Lumps | `crates/edge-lump/`, `src/w_wad.rs`, `src/node_builder.rs`, `src/bridge.rs`, `src/engine.rs`, `src/lib.rs`, `Cargo.toml`, `Cargo.lock`, `tests/w_wad.rs`, and in C++ `w_wad.*`, `e_bridge.cc`, `p_setup.cc`, `r_colormap.cc`, `w_flat.cc`, `w_sprite.cc`, `w_texture.cc`, `m_misc.*`, `l_glbsp.h` and `file_sub.*` |
| 4. Completing definitions | `crates/edge-ddf/`, and the new field `initial_state` in `crates/edge-core/src/domain/attack.rs` |
| 5. Maths | `src/m_math.rs`, `src/m_bbox.rs` and their tests, `src/lib.rs`, and in C++ `m_math.*`, `m_bbox.*`, `ddf/main.cc` and `ddf/states.cc` |
| 6. Simulation | `src/play.rs`, `src/play/`, `tests/play/`, `src/lib.rs`, `tests/gameplay.rs` with its new recordings and the directory `changed_map/`, and in C++ `rust_layout.cc`, `rust_layout_ddf.cc`, all deleted `p_*.cc`, and the changes in the headers `p_*.h` and in the other files which are not in this table |
| 7. Definitions | `src/w_ddf.rs`, `src/def_export.rs`, `src/def_export/`, `src/repeat_limit.rs`, `src/logger.rs`, `src/play/ddf/`, `tests/w_ddf.rs`, `tests/repeat_limit.rs`, `crates/edge-ddf/`, `crates/edge-parse/`, `own_text` in `crates/edge-core/`, and in C++ `ddf/`, `e_bridge_ddf.cc`, `rust_layout_ddf.cc` and `w_wad.*` |
| 8. Cache with a limit | `crates/edge-lump/` (`LumpData`, `CachingLumpService`), `src/w_wad.rs`, `tests/w_wad.rs`, and in C++ `w_wad.*`, `con_main.cc`, `vm_coal.cc`, `rad_trig.*` |
| 9. Scripts | `crates/edge-rts/`, `rad_script_action.rs` in `crates/edge-core/`, `src/w_rts.rs`, `src/script_export.rs`, `src/play/rad_*.rs`, their tests, and in C++ `rad_*`, `w_wad.*`, `e_bridge.cc`, `rust_layout_ddf.cc`, and the helpers deleted from `ddf/` |
| 10. Answers and tools | `tests/demos/E2M8.txt`, `tools/compare/`, and `EXCLUDED` in `build.rs` with the include in `n_network.cc` |
| Last | The documents, which describe all of this |

Commit 6 cannot be divided easily: the headers and `e_bridge.cc` have only their last state. The separate steps of the morning are not in the files. `p_setup.cc` is in commit 3 and 6, because it was changed first and then deleted. The same applies to `e_bridge.cc`, `tests/gameplay.rs` and `src/lib.rs`.

The old C++ cache was made to free lumps before it was replaced, as [lump-cache.md](lump-cache.md#steps) asks for. This step is only in the history of the work, not in the files.

### What was tested in the evening

- **Floating point:** the four old maps give the same results at `-O0`, `-O2` and `-O3`, and with flush-to-zero. The early C++ version (commit `e863ec9`) gives the same as the current one.
- **All levels** of Doom, Doom II, TNT and Plutonia, one minute each with three bots: 132 games have the same checksums in the early and the current version, before and after step 2, and again after each part of step 4. TNT MAP30 stops both after 579 tics ([bug 38](observed-bugs.md#38-a-bot-without-a-weapon-can-crash-the-program)).
- **Memory:** filling freed and new memory with two different values changes nothing in the tests. AddressSanitizer could not be used, because `libasan` is not installed. To install it on Fedora: `sudo dnf install libasan libubsan`.
- **Pictures:** about 90 screenshots of 8 levels are the same before and after step 2, except for the face on the status bar. They were not repeated after step 4. The face also differs between two runs of the old version.
- **Files:** missing, damaged and truncated WADs, a single lump, an add-on with a new flat, and a second start with an existing GWA file.
- **Planted mistakes:** 25 wrong lines in the new files of step 4, one at a time, to see if a test fails. At first, those in forces, fading lights, teleporters to lines, extrafloors and sliding doors were not noticed. Three more recordings of the original version and unit tests now cover them. Only the images of switches are still not covered by a test in the repository.
- **Switches:** before `p_sight` and `p_maputl` were moved, in both versions, a debugger pressed every line of E1M1, E1M5, MAP12 and MAP21. All images on the walls changed in the same way, and changed back.
- **Savegames:** saving after 700 tics and loading after 1,400, on E1M1, E1M8, E3M6 and MAP07, each time without bots. The early and the current version have the same checksums in all 2,100 tics. This was repeated at the very end. There is no permanent test for this, and these maps have no extrafloors.
- **Not tested:** nobody has played or listened. Music and sound effects read from lumps were only run without output. Skins, TX and HI textures, colourmaps of Boom and Hexen maps do not occur in these WADs. Savegames were not tried with bots, in a hub, or from one version to the other.

### What was tested in the morning

*Early version* is the original C++ program, as for the gameplay tests. *The same* means the same checksum in every tic.

- **All levels:** the 132 games of the evening were repeated after each of the 12 files. They are always the same as in the early version.
- **Other options:** 48 games of two minutes on 12 levels: nightmare with items that come back, infighting, and both kinds of deathmatch. All are the same. This was done at the end, with all files in Rust.
- **Formats of levels:** MAP01, MAP07 and MAP16, converted to the format of Hexen, and with GL nodes of versions 3 and 5. All are the same. No real Hexen level was tried.
- **Savegames:** 8 levels, each without and with three bots, saved after 700 tics and loaded after 1,400. All 16 are the same in 2,100 tics, with all files in Rust.
- **New tests in the repository:** 39 unit tests for the simulation, and the gameplay tests `nightmare`, `deathmatch` and `hexen_format`. There were 15 gameplay tests then. `directions` was added later, for bugs 45 and 46.
- **Formatting:** `rustfmt` is installed now. The new files are formatted with it, but not those which existed before.
- **Pictures:** about 65 screenshots of 7 levels, and the first 9 of MAP07, are the same in the early and the current version, except for the face on the status bar. The face also differs between two runs of the early version. With `-screenshot`, MAP07 stops at the same place in both versions. The reason was not examined.
- **Planted mistakes:** 60 wrong lines in the 12 new files, one at a time. The tests in the repository noticed 35 and **did not notice 25**. These lines were compared with C++ only by reading, and by the comparisons above as far as they reach them:

  | File | Not noticed |
  |---|---|
  | `p_map.rs` | The order in which the two sides are tried when aiming |
  | `p_mobj.rs` | The sound of a hard landing, the time until an item comes back, when a monster may come back, the smallest amount of blood, objects which ride on another one, and objects which are partly above the ceiling of their region |
  | `p_user.rs` | How fast the eyes rise after a landing, how fast the red colour fades after death, and the kick of a weapon |
  | `p_weapon.rs` | The order of weapons with the same priority, the first frame of a model, the time until a weapon is idle, and the brightness of a faded weapon |
  | `p_action.rs` | `SLOPE_OFFSET` of an attack, the seventh shot of a spreader, and the angles of the rays of the BFG |
  | `p_setup.rs` | The special flags of old WADs, sliding doors, colourmaps of Boom, deep water tricks, the light at corners, the repair of TNT MAP31, the offset of middle textures, and things on a second floor |

  Those of `p_mobj.rs`, `p_user.rs` and `p_weapon.rs` were tried before the three new recordings. `nightmare` may notice some of them now. Several others only change what is displayed, which a checksum of the game can never show.
- **Not tested:** nobody has played or listened. In savegames: hubs, moving sliding doors, pressed switches, items which wait to come back, and loading the savegame of another version. Probably never run: the jetpack, swimming, ladders, zoom, path following, `BECOME` and weaknesses.

### What was tested after 07:30

- **Definitions:** a debugger wrote all definitions in memory to a file, with the old and the new reader: for the four games, two mods of the tests, `-ddf`, `-lax`, `-strict`, and 14 generated mods which use every field and action of DDF, about 1,290 entries. All are the same, except `sectortype_c::crush`, which C++ never sets and nothing reads. 8 generated entries were left out, because the old reader refused them.
- **Messages** while reading are the same, except that with `-lax` warnings about mistakes now also name the line and the entry.
- **Gameplay,** compared with the early version: all 132 levels, 48 games with other options, 16 savegames and 12 levels in other formats are the same.
- **Cache:** the 132 levels were also played with a limit of 0, while the C library overwrote all freed memory (`MALLOC_PERTURB_`). The result is the same, so no C++ code of these games uses a lump after releasing it.
- **Pictures:** 1,540 screenshots of 8 levels. They differ from the early version as often as two runs of the early version: the face on the status bar, and the wipe between screens on MAP07.
- **Not tested:** nobody has played or listened. Real mods were not tried, only the WADs of the four games and the files named above.

### What was tested in step 5

*Early version* is the original C++ program. All of this is with the final code, except where noted.

- **Scripts in memory:** a debugger wrote all definitions and scripts to a file, in both versions: for the four games, two mods of the tests, other options, and 20 generated mods, 4 of them with every command of RTS. All 29 files are the same, including the checksums for savegames.
- **Running scripts:** a script with nearly all actions was added to all 132 levels. The checksums are the same in both versions. Five of these games (E1M9, E2M9, E3M2, Plutonia MAP14 and TNT MAP09) crash in both, in the same tic, because of [bug 38](observed-bugs.md#38-a-bot-without-a-weapon-can-crash-the-program). Scripts which jump to another level and to a hub were tried on MAP01 only.
- **Without this script:** all 132 levels, 48 games with other options, 16 savegames and 12 levels in other formats are the same. The levels and savegames were played just before the last change, which only added comments.
- **Pictures:** 1,540 screenshots of 8 levels differ from the early version as often as two runs of the early version. 16 pictures with tips are the same.
- **Messages** have the same text, but now look like those of DDF: "Error occurred near line 5 of …" below the warning, instead of "Found problem near line 5 of …" above it. In strict mode, errors now also name the line.
- **Not tested:** nobody has played or listened. The menu of a script was opened, but not seen, and nothing was chosen in it. Savegames in a hub, and scripts of real mods, were not tried.

## Open questions

### After 07:30

| | Question | Recommendation |
|---|---|---|
| 49 | **Size of the cache.** Lumps stay in memory up to 16 MB (`CACHE_LIMIT` in `src/w_wad.rs`). A level needs 1 to 2.5 MB, and the whole `DOOM2.WAD` has 14 MB. Is this a good limit? | **Decided:** yes |
| 50 | **Definitions exist twice,** in Rust and as C++ objects. The Rust ones are freed after copying. This now applies to scripts too. Should the simulation use the Rust ones directly? | **Decided:** yes, with the new architecture, in step 12. Until then, both sides need the same addresses |
| 51 | **Endless loop** ([bug 52](observed-bugs.md#52-a-closed-pipe-can-stop-the-program-from-ending)), also in the early version. Keep it until the review? | **Decided:** yes, as the other bugs |


### Morning of 2 January

| | Question | Recommendation |
|---|---|---|
| 44 | **Reading behind tables** ([bugs 45](observed-bugs.md#45-monsters-without-a-direction-read-behind-a-table) and [46](observed-bugs.md#46-the-seventh-shot-of-a-spreader-reads-behind-a-table)). In C++, the result depends on how the program was built. Rust has fixed values: for bug 45 those of the C++ release build, and for bug 46 a shot straight ahead. Is this acceptable? | **Decided:** bug 45 is fixed: these directions have no speed. Bug 46 does the same as the C++ release build, and is to be reviewed. Both are done |
| 45 | **Damaged levels.** `p_setup.rs` checks every number of a level which is an index, and ends the program if one is wrong. C++ read wrong memory in several cases. Real levels with such mistakes, which happened to work, no longer start. Is this acceptable? It follows the decision of question 24 | **Decided:** yes |
| 46 | **Next step.** Steps 3 (definitions) and 5 (scripts) have crates which the engine does not use yet. Step 3 comes first in the plan, and would remove many of the 38 bridge functions which the simulation needs. Continue with step 3? | **Decided:** yes, step 3 |
| 47 | **Tools.** The comparison with the early version of all levels, options and savegames uses scripts outside the repository, in a temporary directory. They will be lost. Should they become part of `tools/` or tests? | **Decided:** yes. They are in `tools/compare/` |
| 48 | **Repeated helpers.** Some small functions exist in several files of `src/play/`, such as those which start a sound. Clean up now, or with the new architecture? | **Decided:** with the new architecture, in a commit of its own |


### Evening of 1 January

| | Question | Recommendation |
|---|---|---|
| 34 | **New recordings** (decision 2 of the plan). Do you accept them? The game now takes another course than EDGE 1.35 did, with the same rules | **Decided:** yes |
| 35 | **Network code** (decision 3 of the plan). May `n_bcast.*` and `n_reliable.*` be deleted? They are the last unused files. `n_network.cc` and `m_netgame.cc` still include them | **Decided:** keep them for later reference, but do not compile them. Done: they are in the list `EXCLUDED` of `build.rs`. `m_netgame.cc` still includes `n_reliable.h`, for the address of a player in its list |
| 36 | **Demos.** Their commands are the same, but they now lead elsewhere: on E2M8 the player no longer reaches the exit, so no demo ends there. Record E2M8 again by hand? | **Decided:** yes, and done. The new E2M8 has 11,733 tics and ends at the exit |
| 37 | **Bots without a weapon** ([bug 38](observed-bugs.md#38-a-bot-without-a-weapon-can-crash-the-program)). Fix it now, although bugs are kept until the review? | **Decided:** no. It stays an existing bug, and TNT MAP30 is ignored for the moment |
| 38 | **Bugs 39 and 40** had to be fixed, because the data of lumps is now freed and shared. Is this acceptable? | **Decided:** bug 40 yes. For bug 39, the repair of TNT MAP31 is to be replaced after the migration by a script which runs when the level is loaded. Until then, the current fix stays, and the level is not tested |
| 39 | **Lump cache.** The three [decisions](lump-cache.md#decisions-needed) were taken as recommended. Do you agree? | **Decided:** no, a cache with a limit and without copies, see [lump-cache.md](lump-cache.md#result). Done |
| 40 | **Folders.** The plan names folders such as `src/wad/` and `src/ddf/`, which is older than the rule of one crate for each topic. Should it name crates instead? | **Decided:** yes, crates. Only code which connects a crate to C++ goes into `src/`. The plan is changed |
| 41 | **Flats, textures, sprites and models** (rest of step 2). They fill lists of `image_c`, which belongs to the renderer. Port them now, or with step 9? | With step 9. Until then, they only call `edge-lump` |
| 42 | **Two differences in `edge-ddf`.** A level with an unknown episode now gives a warning ([bug 19](observed-bugs.md#19-a-level-with-an-unknown-episode-gives-no-warning)). A `SPAWN_OBJECT_STATE` such as `PAIN:9` beyond the last state of all is an error, where C++ reads past the end of the list. Is this acceptable? | **Decided, review later:** yes |
| 43 | **Order of the next files.** `p_blockmap.cc` has the lists of things, which nearly all other files change. Port it next, as planned? | **Done without waiting for the answer,** together with all other files |

### Earlier questions

Answers marked with **review later** are used for now, and are to be reviewed after the migration: questions 2, 3, 19, 20 and 42.

### Objects and events

| | Question | Recommendation |
|---|---|---|
| 1 | **Random numbers.** When a sound has several variants, C++ chooses one with `M_Random`. The simulation uses the same numbers for the decisions of bots, and for effects such as flickering lights, smoke, the sounds of monsters and the amount of blood. Monsters decide with `P_Random`, which sounds never use. If `edge-sfx` chooses after the tic, bots and effects get other numbers than in C++, and only when sound is on. Is this acceptable? | **Decided:** no. The simulation chooses with `M_Random`, and `edge-sfx` plays what the event says. Otherwise, the players of a network game could hear different things. This must not change before the comparison with C++ is complete. Done, see [data-structures.md](data-structures.md#sounds) |
| 2 | **Launch sound of a projectile.** For the displayed player, it comes from the player, so a new shot can cut off the last one. For all others, it comes from the projectile. The simulation does not know who is displayed any more. Who decides? | **Decided, review later:** the event names both sources, and `edge-sfx` chooses. Done |
| 3 | **Own sounds.** For weapons, pickups, jumps and the jetpack, C++ compares with `consoleplayer` instead of `displayplayer`. In Rust, all sounds use the displayed player. This differs only while watching another player. Is this acceptable? | **Decided, review later:** yes. Done |
| 4 | **Savegames.** The light, the skin and smooth movements are only in `Robj`, but C++ saves the light and the skin. Should savegames also read `Robj`, or should `Mobj` keep a copy? | **Decided:** the renderer offers a state which can be read and written (`RendererState`). It does not influence the simulation, so it must not be shared with it. This is now rule 6 for crates in the [coding standards](coding-standards.md#crates) |
| 5 | **When to switch.** The migration plan keeps `mobj_t` shared with C++ until step 12. Should `Mobj` replace it earlier, for example when the simulation is ported in step 4? | **Decided:** no. Translate first, so that the gameplay tests can compare each file |
| 6 | **Other shared structures.** `player_t`, `sector_t`, `side_t` and `line_t` are shared in the same way. Should they be divided next? | **Decided:** yes, and done |
| 7 | **Hovering things.** Things with `HOVER` move up and down by 4 units, once in 64 tics. Only the display does this. So that they do not all move together, C++ adds an offset calculated from the memory address of the object (`GetHoverDZ` in `r_things.cc`). Rust has no such address. Can it use the `MobjId`? The movement looks the same, but not at the same moment | **Decided:** yes, when the drawing of things is ported. The address is usually different each time the game starts, so there is nothing to compare with. The `MobjId` is the same for all players of a network game and after loading. Its `index` must be spread over the whole circle, for example with a multiplication: in the C++ formula, objects with neighbouring numbers would move together |

### DDF and RTS

| | Question | Recommendation |
|---|---|---|
| 8 | **After loading.** `DDF_CleanUp` is not ported. It checks that important definitions exist, such as the style `DEFAULT`, and finds the things that attacks, lines and other things refer to, with `BLOOD` and `ITEM_RESPAWN` as defaults. It also adds a few images which the engine needs, such as `DLIGHT_EXP`, if a mod does not have them. Where does this belong? | **Done:** a separate service in `edge-ddf`, `DefCompletionService` |
| 9 | **Levels** (bug 13). Extending a level or using it as a template always fails. Fix it now, or after the migration? | **Decided:** after the migration, as for the other bugs |
| 10 | **Shared benefits** (bug 14). `SharedList` exists only to reproduce this bug. Keep it until the review? | **Decided:** yes |
| 11 | **Berserk in scripts** (bug 18). In C++, this changes an unrelated thing. Rust does not reproduce it, because `edge-rts` cannot change definitions. Is this acceptable? | Yes |
| 12 | **Binary numbers.** C++ accepts `0b101` only if it was built with a recent C library (glibc 2.38 or later). Rust never does. Should it? | **Decided:** no. EDGE 1.35 is from 2010, long before such a C library |
| 13 | **Repeated warning.** C++ shows the warning about `DLIGHT_RADIUS` only three times. Rust shows it each time. Should it stop as well? | **Decided:** yes, but in the code which shows the warnings. Done in `src/logger.rs`, with the same messages as in C++ |
| 14 | **Scripts.** The checksum of each script and the special tags of `WAIT_UNTIL_DEAD` are not ported. Savegames need the first, running the scripts the second. Leave both until then? | **Decided:** yes. Both are done now, with step 5 |

### Sectors, lines and players

| | Question | Recommendation |
|---|---|---|
| 15 | **Shape of the level.** Corners, walls and the BSP tree never change after loading, and the simulation and the renderer both need them. Where do they belong? | **Decided:** in their own crate, `edge-bsp`, as a container which all can only read |
| 16 | **Lines on the automap.** C++ saves which lines the player has seen. In Rust, only `Rline` knows this. It is the same problem as in question 4 | **Decided:** as question 4 |
| 17 | **Values of players,** such as health, ammunition, armour, keys and the height of the eyes. For an object, each change is an event of its own. For a player, all values are sent together at the end of a tic, if at least one has changed. Is this acceptable? | **Decided:** no. Each change of a player is an event of its own too, because the order can be important to the listener. Done |
| 18 | **Automap.** It needs the lines, objects and view of the renderer. Does it belong to `edge-renderer` or to `edge-hud`? | **Decided:** neither. It is a layer of its own in `edge-automap` |
| 19 | **Names of images.** Events contain the name and the kind of an image. In C++, different names can find the same image: `F_SKY` and `F_SKY1`, upper and lower case, and a wall texture with the same name if a flat is missing. In Rust, these are different references. Stairs compare the floors of neighbours (`p_plane.cc`), and could stop where C++ goes on. Who finds the real image? | **Decided, review later:** the code which loads the level, so that each image has only one reference |
| 20 | **Input.** C++ keeps the keys pressed and the network data in `player_t`. Should `Player` have them too? | **Decided, review later:** no. C++ and `player_t` stay as they are. Later, `Player` gets no input, and the tic gets the input of all players. This is also a note for a future networking project |

### Shape of the level, savegames and automap

| | Question | Recommendation |
|---|---|---|
| 21 | **Other values which only the display uses.** In C++, the simulation writes `kick_offset`, `extralight`, `effect_colourmap` and `effect_left` of a player, but never reads them. They are still fields of `Player`. Does the principle of question 4 apply to them too? | **Decided:** yes, and done. They are events of the map object for the renderer, and no longer in the simulation |
| 22 | **Numbers of objects in savegames.** `RendererState` refers to objects by their `MobjId`. Do they keep these numbers after loading? | **Decided:** yes. Savegames contain the identifiers of objects, and loading checks them, see [data-structures.md](data-structures.md#identifiers-in-savegames) |
| 23 | **Savegames without the part of the renderer,** for example from a server without a display. Is this an error? | **Decided:** it is a recoverable error. Show a warning and continue. Skins, lights and the automap then start as in a new level |
| 24 | **Damaged levels.** `Bsp::new` stops at the first mistake, also where C++ continued and read wrong memory. Is this acceptable? | **Decided:** yes |
| 25 | **Damaged savegames.** If the part of the simulation is damaged, loading must fail. What if only the part of the renderer is? | **Decided:** it is a recoverable error, as question 23. Show a warning and continue without this part |

### Random numbers

| | Question | Recommendation |
|---|---|---|
| 26 | **`M_Random` in network games.** Choosing in the simulation is not enough for all players to hear and see the same. In C++, only the state of `P_Random` is the same for all at the start of a game. `M_Random` is not, and menus and the wipe between screens also take numbers from it. So the computers would still choose differently. It also causes [bug 29](observed-bugs.md#29-the-option-for-more-blood-can-break-the-playback-of-a-game). What should happen after the comparison with C++ is complete? | Set the state of `M_Random` at the start of a game too, and give menus and the wipe their own random numbers. Always choose sounds, also with `-nosound` |

### Nodes and scripts

| | Question | Recommendation |
|---|---|---|
| 27 | **Errors when writing nodes.** If the disk is full, for example, C++ continued with an incomplete GWA file, and would load it again at the next start. Rust stops with a message. Is this acceptable? | **Decided:** yes |
| 28 | **Results which are not a number,** such as the root of -2. In COAL, they are equal to every number. This came from `-ffast-math`, which is no longer used, but `edge-coal` still does the same on purpose. Keep it? | **Decided:** keep it until the review |
| 29 | **Step 0** of the original plan removes `-ffast-math` from the C++ code and makes new recordings for the gameplay tests. Is this acceptable? | Yes. **Done without waiting for the answer,** because the later steps are compared with these recordings. Accepted, see question 34 |

### Demos

| | Question | Recommendation |
|---|---|---|
| 30 | **Output format.** "The user must specify the output format" was understood as a choice between text and binary on the command line, without a default. Is this what was meant? | **Decided:** either meaning is good, so it stays as it is |
| 31 | **Playback.** It was not asked for at first. Add it? | **Decided:** yes, and done: `-playdemo <file>` |
| 32 | **Unrecorded actions.** Cheats, console commands and choices in the menus of RTS scripts change the game, but are not in the demo. Should cheats be turned off while recording? | **Decided:** no, demos are only for debugging |
| 33 | **Contents of the checksum.** It did not have the weapons, keys and powers of players, or the state of lines and scripts. Add them? | **Decided:** yes, and done. Lines include the floors, ceilings, doors and switches they have set in motion |

### What was not tested

- **Demos:** four demos recorded by hand, with 26,451 tics, are played by `tests/demos.rs`. MAP01 and E2M8 end at the exit of the level, MAP07 and E2M1 when the player quits. 12 more games with random key presses, with and without bots, were recorded in real time and played with the same checksums. Levels which are part of a hub were not tried.
- **The size of the screen** changed the checksum at first, because the renderer marks the lines it has drawn for the automap (`MLF_Mapped`). This mark is no longer part of it. The checksums in the four demos were converted: a temporary program compared each old one while it calculated the new one. Demos recorded before this no longer match.
- **New checksum:** the original C++ program first reproduced the old recordings, and then made the new ones. The current program gives the same in 8 runs of each level. Only E1M8 and MAP07 have a script, which waits for the death of monsters. Two more games, with a script which waits, repeats and is turned off and on, also gave the same in both programs.

- **Nodes:** the GWA files are the same as those of the C version, except for the time in them, for the 34 installed WADs with levels, 6,000 random levels and a very large one. Of 3,000 damaged WADs, 4 differ, see [Differences of step 1](#differences-of-step-1). Hexen levels and polyobjects occur only in the random levels.
- **Scripts:** the instructions and results are the same as in C++ for the scripts of EDGE, and for over 43,000 of 44,000 random and damaged scripts. In about 460 others C++ crashed, and about 140 differ. Those examined were variables without a value, a few cases at the limit of the stack, a zero with another sign, and one script which needed more than 256 MB for texts.
- **In the game:** old and new version show the same 3,105 pictures on E1M1 and MAP07, including the status bar. Scripts of add-ons were not tested.

- **Against C++:** the DDF and RTS parsers give the same results as the C++ code for all standard files and for over 100,000 random files. The random files did not include sounds, playlists, switches and animations. This also leaves out the warning of question 13 and input for which the C++ code crashes or has no defined result.
- **Against the game:** the objects and events have only unit tests and tests with random changes. They cannot be compared with C++ before the simulation uses them.
- **Sectors:** adding and moving extrafloors, the light below them and the height of the sky give the same results as the C++ functions for 20,000 random maps. The angle between two points does so for 300,000 pairs.
- **Shape of the level:** all calculated values are the same as in C++ for 50,000 random levels, and 40 points in each are in the same subsector. These levels were random numbers, not real maps.
- **Identifiers in savegames** are only checked in memory: a test with random changes saves and loads the objects after each tic. There is no file format yet.
- **Automap and the state of the renderer** have only unit tests. For the automap, the test with random changes covers its copy of the level, not the colours.
- **Lines, players and the status bar** have only unit tests and a test with random changes. Their Rust code was not compared with C++.
- **Gameplay tests:** all 15 pass with the WADs of Doom and Doom II. They now also test `edge-lump`, but not the other new crates.
