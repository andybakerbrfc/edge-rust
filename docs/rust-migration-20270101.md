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

All items are done, except the Boom generalisations, which are skipped as planned. The engine uses `edge-bsp-gen`, `edge-coal` and `edge-demo`. It does not use the other new crates yet.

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

25 new bugs of the C++ code are in [observed-bugs.md](observed-bugs.md), numbers 13 to 37. Numbers 30 to 36 are from step 1, and number 37 was found with demos.

### Differences of step 1

These do not occur with the WADs and scripts of the games:

- **Damaged WADs.** A lump with a negative position counts as missing. C++ read whatever came next in the file.
- **Errors when writing the GWA file** end the program with a message. In C++ they were only warnings.
- **Variables without a value** in COAL scripts can contain another number than in C++, where it was the address of a text.
- **Memory for texts.** A COAL script stops with an error when the texts it makes in one run need more than 256 MB. C++ had no limit: it finished one random script which needed over 400 MB, and crashed on texts which grew without end. **Decided:** this difference is tolerable. The original Doom ran in 8 MB, so 256 MB is already more than enough.
- **Messages.** Errors in COAL scripts have `ERROR:` in front. `debug.txt` has more details about the nodes.

## Open questions

Answers marked with **review later** are used for now, and are to be reviewed after the migration: questions 2 and 3.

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
| 8 | **After loading.** `DDF_CleanUp` is not ported. It checks that important definitions exist, such as the style `DEFAULT`, and finds the things that attacks, lines and other things refer to, with `BLOOD` and `ITEM_RESPAWN` as defaults. It also adds a few images which the engine needs, such as `DLIGHT_EXP`, if a mod does not have them. Where does this belong? | A separate service in `edge-ddf`, as the next task |
| 9 | **Levels** (bug 13). Extending a level or using it as a template always fails. Fix it now, or after the migration? | After the migration, as for the other bugs |
| 10 | **Shared benefits** (bug 14). `SharedList` exists only to reproduce this bug. Keep it until the review? | Yes |
| 11 | **Berserk in scripts** (bug 18). In C++, this changes an unrelated thing. Rust does not reproduce it, because `edge-rts` cannot change definitions. Is this acceptable? | Yes |
| 12 | **Binary numbers.** C++ accepts `0b101` only if it was built with a recent C library (glibc 2.38 or later). Rust never does. Should it? | No |
| 13 | **Repeated warning.** C++ shows the warning about `DLIGHT_RADIUS` only three times. Rust shows it each time. Should it stop as well? | Yes, but in the code which shows the warnings |
| 14 | **Scripts.** The checksum of each script and the special tags of `WAIT_UNTIL_DEAD` are not ported. Savegames need the first, running the scripts the second. Leave both until then? | Yes |

### Sectors, lines and players

| | Question | Recommendation |
|---|---|---|
| 15 | **Shape of the level.** Corners, walls and the BSP tree never change after loading, and the simulation and the renderer both need them. Where do they belong? | **Decided:** in their own crate, `edge-bsp`, as a container which all can only read |
| 16 | **Lines on the automap.** C++ saves which lines the player has seen. In Rust, only `Rline` knows this. It is the same problem as in question 4 | **Decided:** as question 4 |
| 17 | **Values of players,** such as health, ammunition, armour, keys and the height of the eyes. For an object, each change is an event of its own. For a player, all values are sent together at the end of a tic, if at least one has changed. Is this acceptable? | **Decided:** no. Each change of a player is an event of its own too, because the order can be important to the listener. Done |
| 18 | **Automap.** It needs the lines, objects and view of the renderer. Does it belong to `edge-renderer` or to `edge-hud`? | **Decided:** neither. It is a layer of its own in `edge-automap` |
| 19 | **Names of images.** Events contain the name and the kind of an image. In C++, different names can find the same image: `F_SKY` and `F_SKY1`, upper and lower case, and a wall texture with the same name if a flat is missing. In Rust, these are different references. Stairs compare the floors of neighbours (`p_plane.cc`), and could stop where C++ goes on. Who finds the real image? | The code which loads the level, so that each image has only one reference |
| 20 | **Input.** C++ keeps the keys pressed and the network data in `player_t`. Should `Player` have them too? | No. Pass the input of all players to the tic. A tic then depends only on its arguments, which also helps demos and network games |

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
| 27 | **Errors when writing nodes.** If the disk is full, for example, C++ continued with an incomplete GWA file, and would load it again at the next start. Rust stops with a message. Is this acceptable? | Yes |
| 28 | **Results which are not a number,** such as the root of -2. In COAL, they are equal to every number. This comes from `-ffast-math`, and `edge-coal` does the same on purpose. Keep it? | Until the review. No script of EDGE depends on it |
| 29 | **Step 0** of the original plan is not done: it removes `-ffast-math` from the C++ code and makes new recordings for the gameplay tests. Steps 2 and 3 do not need it, step 4 (the simulation) does. Do it next? | Yes, before step 2, so that all later steps are compared with the final recordings |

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
- **New checksum:** the original C++ program first reproduced the old recordings, and then made the new ones. The current program gives the same in 8 runs of each level. These levels have no scripts. Two more games, with a script which waits, repeats and is turned off and on, also gave the same in both programs.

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
- **Gameplay tests:** all four pass with the WADs of Doom and Doom II. They do not use the other new crates yet.
