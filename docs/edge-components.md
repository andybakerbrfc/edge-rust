# EDGE components

The components of the EDGE source code, with their files and data structures.
Based on the working tree of 31 December 2026 (branch `feature/rust`).
For the plan to move them to Rust, see [rust-migration.md](rust-migration.md).

- Fields ending in `[]` are arrays and fields ending in `()` are function pointers. Long enumerations are shortened.
- *Uses* and *Used by* count the functions and variables that are shared, taken from the symbols of the compiled objects. Inline functions and plain access to structure fields are therefore not counted.
- *Not compiled* files are excluded in `build.rs`.

## Overview

The C++ part has 418 source files, 172,903 lines and 586 named types. *Globals* counts the static objects in data that is writable or needs relocation. *Interface* counts the functions and variables which other components use.

| | Component | Files | Lines | Globals | Interface |
|---:|---|---:|---:|---:|---:|
| 1 | [Rust host](#1-rust-host) | 11 | 1,499 | | |
| 2 | [Engine core](#2-engine-core) | 21 | 4,018 | 40 | 43 |
| 3 | [Platform layer](#3-platform-layer) | 11 | 2,398 | 23 | 25 |
| 4 | [Console](#4-console) | 7 | 2,702 | 31 | 23 |
| 5 | [Menus and settings](#5-menus-and-settings) | 11 | 6,595 | 178 | 38 |
| 6 | [EPI library](#6-epi-library) | 84 | 17,209 | 14 | 83 |
| 7 | [WAD and resources](#7-wad-and-resources) | 17 | 6,277 | 36 | 35 |
| 8 | [DDF definitions](#8-ddf-definitions) | 38 | 19,616 | 159 | 83 |
| 9 | [DEH_EDGE](#9-deh_edge) | 40 | 16,859 | 102 | 7 |
| 10 | [glBSP](#10-glbsp) | 24 | 11,532 | 53 | 5 |
| 11 | [COAL virtual machine](#11-coal-virtual-machine) | 9 | 4,068 | 12 | 1 |
| 12 | [COAL bindings](#12-coal-bindings) | 4 | 1,815 | 6 | 5 |
| 13 | [World and play simulation](#13-world-and-play-simulation) | 30 | 25,682 | 115 | 206 |
| 14 | [RTS scripts](#14-rts-scripts) | 6 | 5,280 | 24 | 19 |
| 15 | [Savegames](#15-savegames) | 12 | 7,542 | 86 | 25 |
| 16 | [Game flow and input](#16-game-flow-and-input) | 12 | 6,280 | 154 | 104 |
| 17 | [Networking](#17-networking) | 10 | 1,834 | 13 | 14 |
| 18 | [Renderer](#18-renderer) | 36 | 16,454 | 173 | 94 |
| 19 | [HUD and automap](#19-hud-and-automap) | 10 | 3,064 | 70 | 61 |
| 20 | [Sound and music](#20-sound-and-music) | 18 | 5,293 | 42 | 28 |
| 21 | [Timidity](#21-timidity) | 18 | 8,385 | 74 | 7 |
| 22 | [Third-party libraries, data and build](#22-third-party-libraries-data-and-build) | | | | |

COAL, DEH_EDGE and glBSP use nothing from the rest. All other C++ components, including EPI, DDF and Timidity, depend on each other in a cycle, directly or indirectly. For EPI and Timidity the only cause is the printing of messages.

### Main links

An arrow points from a component to one that it uses. This diagram shows the links with at least 15 shared functions and variables, and the strongest link of every component that would otherwise have no arrow in one direction.

```mermaid
flowchart TB
    subgraph g0["Program"]
        host["1. Rust host"]
        core["2. Engine core"]
        game["16. Game flow and input"]
        net["17. Networking"]
    end
    subgraph g1["Interface"]
        menu["5. Menus and settings"]
        console["4. Console"]
        hud["19. HUD and automap"]
        vm["12. COAL bindings"]
        coal["11. COAL VM"]
    end
    subgraph g2["Gameplay"]
        sim["13. World and simulation"]
        rts["14. RTS scripts"]
        save["15. Savegames"]
    end
    subgraph g3["Output"]
        render["18. Renderer"]
        audio["20. Sound and music"]
        timidity["21. Timidity"]
    end
    subgraph g4["Data"]
        wad["7. WAD and resources"]
        ddf["8. DDF definitions"]
        deh["9. DEH_EDGE"]
        glbsp["10. glBSP"]
    end
    subgraph g5["Foundation"]
        epi["6. EPI library"]
        platform["3. Platform layer"]
        ext["22. Third-party libraries"]
    end

    host --> core
    core --> game
    core --> net
    core --> menu
    core --> vm
    core --> render
    core --> audio
    game --> hud
    game <--> sim
    game --> rts
    game --> save
    game --> ddf
    net --> platform
    menu --> game
    menu --> console
    menu --> hud
    menu --> render
    menu --> ddf
    menu --> epi
    console --> render
    hud --> ext
    vm --> hud
    vm --> coal
    sim --> host
    sim --> render
    sim <--> ddf
    rts --> sim
    rts --> ddf
    save --> sim
    save --> ddf
    render --> wad
    render --> epi
    render --> ext
    audio --> timidity
    audio --> epi
    timidity --> platform
    wad --> ddf
    wad --> deh
    wad --> glbsp
    wad --> epi
    ddf --> epi
    glbsp --> ext
    epi --> ext
    platform --> ext
```

### All links

All 187 links, drawn as 131 lines because `<-->` stands for a link in both directions. The numbers behind them are under *Uses* and *Used by* in each component, except for links with the Rust host and the third-party libraries, which are not listed there.

```mermaid
flowchart TB
    subgraph g0["Program"]
        host["1. Rust host"]
        core["2. Engine core"]
        game["16. Game flow and input"]
        net["17. Networking"]
    end
    subgraph g1["Interface"]
        menu["5. Menus and settings"]
        console["4. Console"]
        hud["19. HUD and automap"]
        vm["12. COAL bindings"]
        coal["11. COAL VM"]
    end
    subgraph g2["Gameplay"]
        sim["13. World and simulation"]
        rts["14. RTS scripts"]
        save["15. Savegames"]
    end
    subgraph g3["Output"]
        render["18. Renderer"]
        audio["20. Sound and music"]
        timidity["21. Timidity"]
    end
    subgraph g4["Data"]
        wad["7. WAD and resources"]
        ddf["8. DDF definitions"]
        deh["9. DEH_EDGE"]
        glbsp["10. glBSP"]
    end
    subgraph g5["Foundation"]
        epi["6. EPI library"]
        platform["3. Platform layer"]
        ext["22. Third-party libraries"]
    end

    host <--> core
    core <--> game
    core <--> net
    core <--> menu
    core <--> console
    core <--> hud
    core <--> vm
    core <--> sim
    core <--> rts
    core <--> save
    core <--> render
    core <--> audio
    core <--> wad
    core <--> ddf
    core --> epi
    core <--> platform
    game --> host
    game <--> net
    game <--> menu
    game <--> console
    game <--> hud
    game <--> vm
    game <--> sim
    game <--> rts
    game <--> save
    game <--> render
    game <--> audio
    game --> wad
    game --> ddf
    game --> epi
    game <--> platform
    game --> ext
    net --> host
    net <--> menu
    net <--> console
    net --> ddf
    net <--> platform
    menu --> host
    menu <--> console
    menu <--> hud
    menu <--> sim
    menu <--> rts
    menu <--> save
    menu <--> render
    menu <--> audio
    menu <--> wad
    menu <--> ddf
    menu <--> epi
    menu <--> platform
    menu --> ext
    console --> host
    console <--> hud
    console <--> sim
    console <--> render
    console --> audio
    console <--> wad
    console --> ddf
    console --> epi
    console <--> platform
    console --> ext
    hud --> net
    hud <--> sim
    hud --> render
    hud --> ddf
    hud --> epi
    hud --> platform
    hud --> ext
    vm --> host
    vm --> menu
    vm --> hud
    vm --> coal
    vm --> render
    vm --> audio
    vm <--> wad
    vm --> ddf
    vm --> epi
    vm --> platform
    sim --> host
    sim --> net
    sim <--> rts
    sim <--> render
    sim <--> audio
    sim <--> wad
    sim <--> ddf
    sim --> epi
    sim --> platform
    rts --> host
    rts --> console
    rts --> hud
    rts <--> save
    rts --> render
    rts --> audio
    rts --> ddf
    rts --> epi
    rts --> platform
    save --> sim
    save --> render
    save --> ddf
    save --> epi
    save --> platform
    save --> ext
    render --> host
    render <--> wad
    render --> ddf
    render --> epi
    render <--> platform
    render --> ext
    audio --> host
    audio --> render
    audio --> timidity
    audio --> wad
    audio --> ddf
    audio --> epi
    audio <--> platform
    audio --> ext
    timidity --> menu
    timidity --> platform
    wad --> host
    wad --> rts
    wad --> ddf
    wad --> deh
    wad --> glbsp
    wad --> epi
    wad --> platform
    ddf --> epi
    ddf --> platform
    glbsp --> ext
    epi --> platform
    epi --> ext
    platform --> host
    platform --> ext
```

## 1. Rust host

Startup, command line, main loop and random numbers. Everything here is already in Rust; the C++ code calls some of it through C functions.

### Files

| File | Lines | Contents |
|---|---:|---|
| `src/main.rs` | 5 | Program entry |
| `src/lib.rs` | 15 | Module list |
| `src/engine.rs` | 271 | Startup sequence, main loop, state recorder. Exports `E_EngineShutdown`, `I_PureRandom` |
| `src/bridge.rs` | 184 | Declares and wraps the C++ functions of `cpp/src/e_bridge.cc` |
| `src/args.rs` | 245 | Command line and response files. Exports `M_CheckParm`, `M_GetParm`, `M_CheckBooleanParm`, `M_GetArgument`, `M_GetArgCount` |
| `src/settings.rs` | 233 | Applies options to the settings, decides what to start |
| `src/directories.rs` | 97 | Finds the home, game, cache and save directories |
| `src/game_files.rs` | 198 | Finds the IWAD, `edge.wad` and `edgeds.wad`, lists the files to load |
| `src/path.rs` | 62 | Path functions on bytes |
| `src/c_text.rs` | 48 | `atoi` and C strings |
| `src/random.rs` | 158 | Random numbers. Exports `M_Random`, `P_Random` and related functions |
| `tests/args.rs`, `c_text.rs`, `directories.rs`, `game_files.rs`, `path.rs`, `random.rs`, `settings.rs` | | Unit tests for the files of the same name in `src/` |
| `tests/common/mod.rs` | | Helpers for the unit tests |
| `tests/gameplay.rs`, `tests/gameplay/*.txt` | | Compares 2,100 tics on each of four maps with recorded checksums |
| `tests/random_matches_cpp.rs` | | Compares the random numbers with recorded C++ output |

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `Args` | `src/args.rs:18` | Command line, including response files | `myargv`, `added_parms` |
| `bridge_settings_t` | `src/settings.rs:42` | Settings that are still C++ globals; same layout as in `cpp/src/e_bridge.cc` | `global_flags`, `SCREENWIDTH`, `SCREENHEIGHT`, `SCREENBITS`, `sprite_kludge`, `screenshot_rate`, `use_dlights`, `g_aggression`, `ddf_strict`, `ddf_lax`, `ddf_quiet`, `FULLSCREEN`, `rotatemap`, `nosound`, `nomusic`, `nocdmusic`, `singletics`, `autoquickload` |
| `gameflags_t` | `src/settings.rs:13` | Gameplay options; same layout as in `cpp/src/dm_defs.h` | `nomonsters`, `fastparm`, `respawn`, `res_respawn`, `itemrespawn`, `true3dgameplay`, `menu_grav`, `more_blood`, ... (22 in all) |
| `FirstAction` | `src/settings.rs:183` | What to do after startup (enum) | `ShowTitle`, `LoadGame`, `NewGame` |
| `Directories` | `src/directories.rs:14` | Directories in use | `home_dir`, `game_dir`, `ddf_dir`, `cache_dir`, `save_dir`, `shot_dir`, `cfgfile` |
| `filekind_e` | `src/game_files.rs:13` | Kind of data file (enum); same values as in `cpp/src/w_wad.h` | `FLKIND_IWad`, `FLKIND_PWad`, `FLKIND_EWad`, `FLKIND_DWad`, `FLKIND_HWad`, `FLKIND_Lump`, `FLKIND_DDF`, `FLKIND_RTS`, `FLKIND_Deh` |
| `raw_filename_c` | `src/game_files.rs:30` | File to load | `filename`, `kind` |
| `MainWads` | `src/game_files.rs:47` | The WADs loaded first | `iwad`, `edge_wad`, `definitions_wad` |
| `Random` | `src/random.rs:37` | Two independent random sequences | `m_index`, `p_index`, `p_step` |
| `StateRecorder` | `src/engine.rs:210` | Writes the checksum of each tic | `file`, `remaining` |

## 2. Engine core

What is left of the main program after startup and the main loop moved to Rust, plus the small helpers and global declarations which every engine file uses.

21 files, 4,018 lines.

- **Uses:** Renderer (21), Game flow and input (17), DDF definitions (13), WAD and resources (12), Platform layer (11), Menus and settings (11), Console (11), Sound and music (9), World and play simulation (8), HUD and automap (7), Networking (4), EPI library (4), COAL bindings (3), Savegames (2), RTS scripts (2)
- **Used by:** Renderer (14), Menus and settings (11), World and play simulation (10), WAD and resources (8), Game flow and input (7), Savegames (5), RTS scripts (5), Console (5), Platform layer (3), HUD and automap (3), DDF definitions (3), Sound and music (3), COAL bindings (1), Networking (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/dm_defs.h` | 243 | Game-wide constants, game state, skill, game flags |
| `cpp/src/dm_state.h` | 191 | Declarations of the global game state |
| `cpp/src/dstrings.h` | 60 | Fixed strings |
| `cpp/src/e_bridge.cc` | 594 | C functions called by Rust, plus the globals left over from `e_main.cc` |
| `cpp/src/e_display.cc` | 425 | Draws each frame, title screen, startup progress bar |
| `cpp/src/e_main.h` | 67 | Application state flags and shared startup globals |
| `cpp/src/e_search.h` | 178 | `QSORT` macro |
| `cpp/src/e_splash.cc` | 649 | Old animated splash screen *(not compiled)* |
| `cpp/src/e_statehash.cc`, `.h` | 114 | Per-tic checksum of the game state, for `tests/gameplay.rs` |
| `cpp/src/i_defs.h` | 30 | Header included first by every engine file |
| `cpp/src/m_argv.h` | 48 | Declares the command-line functions, now in `src/args.rs` |
| `cpp/src/m_bbox.cc`, `.h` | 127 | Bounding boxes stored as `float[4]` |
| `cpp/src/m_logo.cc` | 759 | Embedded logo bitmap |
| `cpp/src/m_math.cc`, `.h` | 150 | Binary-angle trigonometry, `vec2_t`/`vec3_t` |
| `cpp/src/m_random.h` | 50 | Declares the random numbers, now in `src/random.rs` |
| `cpp/src/version.h` | 32 | Version numbers |
| `cpp/src/z_zone.cc`, `.h` | 301 | `Z_Malloc` family: allocation with error checking, cache flushing |

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `bridge_settings_t` | `cpp/src/e_bridge.cc:231` | Settings exchanged with Rust; same layout as in `src/settings.rs` | `global_flags`, `SCREENWIDTH`, `SCREENHEIGHT`, `SCREENBITS`, `sprite_kludge`, `screenshot_rate`, `use_dlights`, `g_aggression`, `ddf_strict`, `ddf_lax`, `ddf_quiet`, `FULLSCREEN`, `rotatemap`, `nosound`, `nomusic`, `nocdmusic`, `singletics`, `autoquickload` |
| `startup_progress_c` | `cpp/src/e_display.cc:71` | Startup progress bar | `perc`, `g_step`, `g_size`, `g_total`, `l_step`, `l_total` |
| `star_info_t` | `cpp/src/e_splash.cc:35` | Star of the old splash screen | `x`, `y`, `t`, `size`, `r`, `g`, `b` |
| `gameflags_t` | `cpp/src/dm_defs.h:97` | Gameplay options; same layout as in `src/settings.rs` | `nomonsters`, `fastparm`, `respawn`, `res_respawn`, `itemrespawn`, `true3dgameplay`, `menu_grav`, `more_blood`, `jump`, `crouch`, `mlook`, `autoaim`, `cheats`, `have_extra`, `limit_zoom`, `shadows`, `halos`, `edge_compat`, `kicking`, `weapon_switch`, `pass_missile`, `team_damage` |
| `mallocheader_t` | `cpp/src/z_zone.cc:54` | Size in front of each `Z_Malloc` block | `size` |
| `vec2_t` | `cpp/src/m_math.h:32` | Vector used throughout the simulation | `x`, `y` |
| `vec3_t` | `cpp/src/m_math.h:52` | Vector used throughout the simulation | `x`, `y`, `z` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `app_state_flags_e` | `cpp/src/e_main.h:48` | `APP_STATE_ACTIVE`, `APP_STATE_PENDING_QUIT` |
| `gamestate_e` | `cpp/src/dm_defs.h:37` | `GS_NOTHING`, `GS_TITLESCREEN`, `GS_LEVEL`, `GS_INTERMISSION`, `GS_FINALE` |
| `skill_t` | `cpp/src/dm_defs.h:76` | `sk_invalid`, `sk_baby`, `sk_easy`, `sk_medium`, `sk_hard`, `sk_nightmare`, `sk_numtypes` |
| `autoaim_t` | `cpp/src/dm_defs.h:89` | `AA_OFF`, `AA_ON`, `AA_MLOOK` |
| `invulfx_type_e` | `cpp/src/dm_state.h:176` | `INVULFX_Simple`, `INVULFX_Complex`, `INVULFX_Textured`, `NUM_INVULFX` |
| `z_urgency_e` | `cpp/src/z_zone.h:31` | `Z_UrgencyNone`, `Z_UrgencyLow`, `Z_UrgencyMedium`, `Z_UrgencyHigh`, `Z_UrgencyExtreme` |
| *(unnamed)* | `cpp/src/m_bbox.h:33` | `BOXTOP`, `BOXBOTTOM`, `BOXLEFT`, `BOXRIGHT` |

## 3. Platform layer

Everything that talks to the operating system or SDL 1.2, except the audio device (see Sound and music) and sockets (see Networking). `i_system.h` is the interface.

11 files, 2,398 lines.

- **Uses:** Sound and music (5), Renderer (4), Menus and settings (3), Engine core (3), Console (3), Networking (2), Game flow and input (2)
- **Used by:** Engine core (11), Renderer (9), Menus and settings (7), Console (7), Game flow and input (6), Networking (5), COAL bindings (4), HUD and automap (4), WAD and resources (3), World and play simulation (3), Savegames (3), RTS scripts (3), EPI library (3), DDF definitions (3), Sound and music (3), Timidity (2)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/i_ctrl.cc` | 636 | SDL keyboard, mouse and joystick events |
| `cpp/src/i_defs_gl.h` | 53 | OpenGL/GLEW include |
| `cpp/src/i_local.h` | 34 | Declarations shared by the platform files |
| `cpp/src/i_sdlinc.h` | 41 | SDL include |
| `cpp/src/i_system.h` | 327 | Declares all platform services |
| `cpp/src/i_video.cc` | 295 | SDL window and GL context |
| `cpp/src/unx_main.cc` | 132 | Old Linux `main`, replaced by `src/main.rs` *(not compiled)* |
| `cpp/src/unx_sysinc.h` | 36 | Linux system includes |
| `cpp/src/unx_system.cc` | 470 | Linux errors, logging, time, sleep, message boxes, startup |
| `cpp/src/w32_sysinc.h` | 68 | Win32 system includes |
| `cpp/src/w32_system.cc` | 306 | Win32 system services *(not compiled)* |

### Main data

State is in file-level variables: the SDL surface and mode in `i_video.cc`, the joystick and key state in `i_ctrl.cc`.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `win32_mixer_t` | `cpp/src/w32_sysinc.h:40` | Win32 mixer device | `handle`, `id`, `channels`, `volctrlid`, `minvol`, `maxvol`, `originalvol` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| *(unnamed)* | `cpp/src/unx_system.cc:208` | `endoom_colours`, `endoom_nonasciichars`, `endoom_droplastline` |

## 4. Console

Command console and console variables (cvars).

7 files, 2,702 lines.

- **Uses:** Renderer (22), Game flow and input (13), WAD and resources (8), Platform layer (7), DDF definitions (7), EPI library (6), Menus and settings (5), HUD and automap (5), Engine core (5), World and play simulation (4), Networking (1), Sound and music (1)
- **Used by:** Menus and settings (13), Engine core (11), HUD and automap (5), Game flow and input (5), World and play simulation (3), Platform layer (3), Renderer (2), WAD and resources (1), RTS scripts (1), Networking (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/con_con.cc` | 1,236 | Console window: drawing, line editing, history |
| `cpp/src/con_gui.h` | 44 | Interface of the console window |
| `cpp/src/con_link.cc` | 245 | Table of every console variable |
| `cpp/src/con_main.cc`, `.h` | 742 | Command parsing, built-in commands |
| `cpp/src/con_var.cc`, `.h` | 435 | `cvar_c` implementation and lookup |

### Main data

- `all_cvars[]` in `con_link.cc` lists every cvar. Other components read the `d` and `f` fields of their `cvar_c` objects directly.
- `builtin_commands[]` in `con_main.cc` lists the commands.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `console_line_c` | `cpp/src/con_con.cc:68` | Line of console text | `line`, `color` |
| `con_cmd_t` | `cpp/src/con_main.cc:43` | Console command | `name`, `func()` |
| `cvar_c` | `cpp/src/con_var.h:24` | Console variable: same value as int, float and string | `d`, `f`, `str`, `modified`, `buffer[]` |
| `cvar_link_t` | `cpp/src/con_var.h:85` | Name, flags and default of a variable | `name`, `var`, `flags`, `def_val` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `visible_t` | `cpp/src/con_main.h:49` | `vs_notvisible`, `vs_maximal`, `vs_toggle` |
| `bufsize_e` | `cpp/src/con_var.h:37` | `BUFSIZE` |

## 5. Menus and settings

Menus, `edge.cfg`, screenshots and cheat codes.

11 files, 6,595 lines.

- **Uses:** Game flow and input (61), Renderer (25), HUD and automap (23), DDF definitions (19), EPI library (16), Console (13), Engine core (11), Sound and music (9), World and play simulation (8), Savegames (7), Platform layer (7), Networking (4), WAD and resources (1), RTS scripts (1)
- **Used by:** Engine core (11), Sound and music (10), Game flow and input (7), Console (5), WAD and resources (3), World and play simulation (3), Renderer (3), Platform layer (3), COAL bindings (2), RTS scripts (2), Timidity (1), Savegames (1), Networking (1), HUD and automap (1), EPI library (1), DDF definitions (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/defaults.h` | 131 | Default values of settings and keys |
| `cpp/src/m_cheat.cc`, `.h` | 543 | Cheat codes |
| `cpp/src/m_menu.cc`, `.h` | 2,272 | Main menu, load/save screens, message boxes |
| `cpp/src/m_misc.cc`, `.h` | 855 | `edge.cfg`, screenshots, debug logging |
| `cpp/src/m_netgame.cc`, `.h` | 1,010 | Multiplayer and bot-match menus |
| `cpp/src/m_option.cc`, `.h` | 1,784 | Option menus, key configuration |

### Main data

- `defaults[]` in `m_misc.cc` maps each name in `edge.cfg` to the address of a global variable.
- The option menus also hold addresses of global variables (`switchvar`).

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `slot_extra_info_t` | `cpp/src/m_menu.cc:159` | Savegame slot as shown in the menu | `empty`, `corrupt`, `desc[]`, `timestr[]`, `mapname[]`, `gamename[]`, `skill`, `netgame`, `has_view` |
| `menuitem_t` | `cpp/src/m_menu.cc:187` | Menu and its items | `status`, `patch_name[]`, `image`, `select_func()`, `alpha_key` |
| `menu_t` | `cpp/src/m_menu.cc:205` | Menu and its items | `numitems`, `prevMenu`, `menuitems`, `style_var`, `draw_func()`, `x`, `y`, `lastOn` |
| `optmenuitem_t` | `cpp/src/m_option.cc:218` | Option menu and its items | `type`, `name[]`, `typenames`, `numtypes`, `switchvar`, `routine()`, `help` |
| `menuinfo_t` | `cpp/src/m_option.cc:235` | Option menu and its items | `items`, `item_num`, `style_var`, `menu_center`, `title_x`, `title_name[]`, `title_image`, `pos`, `key_page[]` |
| `default_t` | `cpp/src/m_misc.h:49` | Setting saved in `edge.cfg` | `type`, `name`, `location`, `defaultvalue` |
| `cheatseq_t` | `cpp/src/m_cheat.h:39` | Cheat code and progress | `sequence`, `p` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `main_e` | `cpp/src/m_menu.cc:288` | `newgame`, `options`, `loadgame`, `savegame`, `readthis`, `quitdoom`, `main_end` |
| `options_e` | `cpp/src/m_menu.cc:372` | `endgame`, `messages`, `scrnsize`, `option_empty1`, `mousesens`, `option_empty2`, `soundvol`, `opt_end` |
| `sound_e` | `cpp/src/m_menu.cc:424` | `sfx_vol`, `sfx_empty1`, `music_vol`, `sfx_empty2`, `sound_end` |
| `opt_type_e` | `cpp/src/m_option.cc:206` | `OPT_Plain`, `OPT_Switch`, `OPT_Function`, `OPT_Slider`, `OPT_KeyConfig`, `OPT_Boolean`, `OPT_NumTypes` |
| `cfg_type_e` | `cpp/src/m_misc.h:39` | `CFGT_Int`, `CFGT_Boolean`, `CFGT_Key` |

## 6. EPI library

Edge Platform Interface: containers, strings, files, maths, and image and sound decoding. It depends on the engine only for printing messages.

84 files, 17,209 lines.

- **Uses:** Platform layer (3), Menus and settings (1)
- **Used by:** DDF definitions (23), Sound and music (20), Renderer (17), WAD and resources (16), Menus and settings (16), Savegames (14), World and play simulation (9), Console (6), HUD and automap (5), RTS scripts (4), Engine core (4), COAL bindings (3), Game flow and input (3)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/epi/arrays.cc`, `.h` | 449 | `array_c`, the untyped growable array behind nearly every EPI and DDF list |
| `cpp/epi/asserts.h` | 57 | `SYS_ASSERT` macros |
| `cpp/epi/bytearray.cc`, `.h` | 244 | Growable byte buffer |
| `cpp/epi/endianess.h` | 109 | Little/big-endian conversion |
| `cpp/epi/epi.h` | 56 | Umbrella header: platform detection, basic types, `Init`/`Shutdown` |
| `cpp/epi/epi_linux.cc`, `.h` | 109 | Linux specifics |
| `cpp/epi/epi_macosx.cc`, `.h` | 98 | macOS specifics *(not compiled)* |
| `cpp/epi/epi_win32.cc`, `.h` | 113 | Win32 specifics *(not compiled)* |
| `cpp/epi/exe_path.cc`, `.h` | 228 | Locates the running executable |
| `cpp/epi/file.cc`, `.h` | 270 | `file_c` interface and its stdio implementation |
| `cpp/epi/file_memory.cc`, `.h` | 183 | Read-only file over a memory block |
| `cpp/epi/file_sub.cc`, `.h` | 170 | File over a section of another file (a lump inside a WAD) |
| `cpp/epi/filesystem.cc`, `.h` | 189 | Directory listing, open, copy, delete: shared part |
| `cpp/epi/filesystem_linux.cc` | 243 | The same: Linux part |
| `cpp/epi/filesystem_win32.cc` | 324 | The same: Win32 part *(not compiled)* |
| `cpp/epi/fxp_bbox.cc`, `.h` | 363 | Fixed-point bounding boxes *(not compiled)* |
| `cpp/epi/fxp_fixed.cc`, `.h` | 1,199 | Fixed-point number type *(not compiled)* |
| `cpp/epi/fxp_vector.cc`, `.h` | 513 | Fixed-point vectors *(not compiled)* |
| `cpp/epi/headers.h` | 34 | Standard library includes |
| `cpp/epi/image_data.cc`, `.h` | 564 | Pixel buffer: scaling, mirroring, palette and alpha operations |
| `cpp/epi/image_hq2x.cc`, `.h` | 3,033 | HQ2X 2x scaler for palettised images |
| `cpp/epi/image_jpeg.cc`, `.h` | 331 | JPEG load/save (libjpeg) |
| `cpp/epi/image_png.cc`, `.h` | 424 | PNG load/save (libpng) |
| `cpp/epi/image_tga.cc`, `.h` | 527 | Targa load |
| `cpp/epi/macros.h` | 65 | `MIN`, `MAX`, `CLAMP` and similar |
| `cpp/epi/math_angle.cc`, `.h` | 463 | Binary angle class |
| `cpp/epi/math_bbox.cc`, `.h` | 370 | 2D/3D bounding boxes |
| `cpp/epi/math_color.cc`, `.h` | 563 | RGBA and HSV colours |
| `cpp/epi/math_crc.cc`, `.h` | 171 | CRC-32 (savegames, level checks) |
| `cpp/epi/math_matrix.cc`, `.h` | 378 | 3x3 and 4x4 matrices |
| `cpp/epi/math_md5.cc`, `.h` | 381 | MD5 (names of cached files) |
| `cpp/epi/math_oddity.cc`, `.h` | 111 | Miscellaneous maths helpers |
| `cpp/epi/math_random.cc`, `.h` | 390 | Table-based random numbers |
| `cpp/epi/math_vector.cc`, `.h` | 602 | Integer and float vectors |
| `cpp/epi/mersenne_twist.cc`, `.h` | 359 | Mersenne Twister generator |
| `cpp/epi/mus_2_midi.cc`, `.h` | 718 | Converts Doom MUS music to MIDI |
| `cpp/epi/path.cc`, `.h` | 243 | Path splitting and joining |
| `cpp/epi/pri_heap.cc`, `.h` | 388 | Priority heap *(not compiled)* |
| `cpp/epi/rawdef_pcx.h` | 62 | PCX file header |
| `cpp/epi/sound_data.cc`, `.h` | 159 | Decoded sound samples |
| `cpp/epi/sound_gather.cc`, `.h` | 258 | Collects decoded chunks into one `sound_data_c` |
| `cpp/epi/sound_wav.cc`, `.h` | 764 | WAV loader, including ADPCM |
| `cpp/epi/str_format.cc`, `.h` | 129 | `STR_Format`: printf into `std::string` |
| `cpp/epi/timestamp.cc`, `.h` | 235 | File modification times |
| `cpp/epi/types.h` | 42 | Fixed-size integer types |
| `cpp/epi/utility.cc`, `.h` | 524 | String box/entry/list, integer arrays, string helpers |
| `cpp/epi/version.h` | 4 | EPI version number |

### Main data

Many classes are inline in the headers, and other components derive from them (`array_c` most of all). The fixed-point files and `pri_heap.cc` are not compiled.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `createfile_s` | `cpp/epi/filesystem_win32.cc:31` | Win32 access flags | `dwDesiredAccess`, `dwShareMode`, `dwCreationDisposition` |
| `my_source_mgr` | `cpp/epi/image_jpeg.cc:44` | libjpeg input over a `file_c` | `pub`, `infile`, `buffer`, `start_of_file` |
| `tga_header_t` | `cpp/epi/image_tga.cc:40` | Targa header | `info_len`, `has_cmap`, `type`, `cmap_start[]`, `cmap_len[]`, `cmap_bits`, `y_origin[]`, `x_origin[]`, `width[]`, `height[]`, `pixel_bits`, `flags` |
| `TrackInfo_c` | `cpp/epi/mus_2_midi.cc:48` | MIDI track being written | `data`, `time`, `velocity`, `lastEvt` |
| `MIDI_c` | `cpp/epi/mus_2_midi.cc:132` | MIDI file being written | `divisions`, `track[]` |
| `mus_header_t` | `cpp/epi/mus_2_midi.cc:174` | MUS file header | `ID[]`, `score_len`, `score_start`, `channels`, `sec_channels`, `instr_count`, `dummy` |
| `gather_chunk_c` | `cpp/epi/sound_gather.cc:25` | One block of samples | `samples`, `num_samples`, `is_stereo` |
| `ADPCMCOEFSET` | `cpp/epi/sound_wav.cc:92` | ADPCM decoder data | `iCoef1`, `iCoef2` |
| `ADPCMBLOCKHEADER` | `cpp/epi/sound_wav.cc:99` | ADPCM decoder data | `bPredictor`, `iDelta`, `iSamp1`, `iSamp2` |
| `fmt_t` | `cpp/epi/sound_wav.cc:108` | WAV format chunk and decoder state | `chunkID`, `chunkSize`, `wFormatTag`, `wChannels`, `dwSamplesPerSec`, `dwAvgBytesPerSec`, `wBlockAlign`, `wBitsPerSample`, `next_chunk_offset`, `sample_frame_size`, `total_bytes`, `fmt` |
| `wav_t` | `cpp/epi/sound_wav.cc:190` | WAV file being read | `fmt`, `bytes_left` |
| `array_c` | `cpp/epi/arrays.h:37` | Untyped growable array; elements are copied as raw memory | `array_block_objsize`, `array_objsize`, `array`, `array_end`, `array_entries`, `array_max_entries` |
| `array_iterator_c` | `cpp/epi/arrays.h:101` | Position in an `array_c` | `parent`, `idx` |
| `bytearray_c` | `cpp/epi/bytearray.h:28` | Growable byte buffer | `array`, `length`, `space` |
| `endian_swapper_c` | `cpp/epi/endianess.h:80` | Byte swapping functions | - |
| `file_c` | `cpp/epi/file.h:28` | Abstract file | - |
| `ansi_file_c` : `file_c` | `cpp/epi/file.h:74` | File over a stdio `FILE *` | `fp` |
| `mem_file_c` : `file_c` | `cpp/epi/file_memory.h:27` | File over memory | `data`, `length`, `pos`, `copied` |
| `sub_file_c` : `file_c` | `cpp/epi/file_sub.h:27` | File over part of another file | `parent`, `start`, `length`, `remain` |
| `filesys_direntry_c` | `cpp/epi/filesystem.h:32` | One directory entry | `name`, `size`, `is_dir` |
| `filesystem_dir_c` : `array_c` | `cpp/epi/filesystem.h:49` | List of directory entries | - |
| `xbox2_c` | `cpp/epi/fxp_bbox.h:28` | Fixed-point box | `lo`, `hi` |
| `xbox3_c` | `cpp/epi/fxp_bbox.h:75` | Fixed-point box | `lo`, `hi` |
| `fix_c` | `cpp/epi/fxp_fixed.h:27` | Fixed-point number | `raw` |
| `xvec2_c` | `cpp/epi/fxp_vector.h:28` | Fixed-point vector | `x`, `y` |
| `xvec3_c` | `cpp/epi/fxp_vector.h:99` | Fixed-point vector | `x`, `y`, `z` |
| `image_data_c` | `cpp/epi/image_data.h:34` | Pixel buffer, 1 to 4 bytes per pixel | `width`, `height`, `bpp`, `flags`, `used_w`, `used_h`, `pixels` |
| `angle_c` | `cpp/epi/math_angle.h:25` | 32-bit binary angle | `bam` |
| `bbox2_c` | `cpp/epi/math_bbox.h:27` | Bounding box | `lo`, `hi` |
| `bbox3_c` | `cpp/epi/math_bbox.h:72` | Bounding box | `lo`, `hi` |
| `color_c` | `cpp/epi/math_color.h:25` | RGBA colour | `r`, `g`, `b`, `a` |
| `hsv_col_c` | `cpp/epi/math_color.h:115` | HSV colour | `h`, `s`, `v` |
| `crc32_c` | `cpp/epi/math_crc.h:28` | Running CRC-32 | `crc` |
| `mat3_c` | `cpp/epi/math_matrix.h:27` | Matrix | `m[]` |
| `mat4_c` | `cpp/epi/math_matrix.h:70` | Matrix | `m[]` |
| `md5hash_c` | `cpp/epi/math_md5.h:34` | MD5 result | `hash[]` |
| `packhash_c` | `cpp/epi/math_md5.h:53` | MD5 working state | `pack[]` |
| `table_rand_c` | `cpp/epi/math_random.h:29` | Table-based generator | `raw` |
| `ivec_c` | `cpp/epi/math_vector.h:28` | Integer 2D vector | `x`, `y` |
| `vec2_c` | `cpp/epi/math_vector.h:70` | Float vector | `x`, `y` |
| `vec3_c` | `cpp/epi/math_vector.h:133` | Float vector | `x`, `y`, `z` |
| `MTRand` | `cpp/epi/mersenne_twist.h:71` | Mersenne Twister state | `state[]`, `pNext`, `left` |
| `priority_heap_c` | `cpp/epi/pri_heap.h:25` | Priority heap | `total_size`, `heap`, `heap_size`, `map` |
| `raw_pcx_header_t` | `cpp/epi/rawdef_pcx.h:34` | PCX header | `manufacturer`, `version`, `encoding`, `bits_per_pixel`, `xmin`, `ymin`, `xmax`, `ymax`, `hres`, `vres`, `palette[]`, `reserved`, `color_planes`, `bytes_per_line`, `palette_type`, `filler[]`, `data[]` |
| `sound_data_c` | `cpp/epi/sound_data.h:34` | Decoded PCM samples | `length`, `freq`, `mode`, `data_L`, `data_R`, `priv_data`, `ref_count` |
| `sound_gather_c` | `cpp/epi/sound_gather.h:33` | Builder for `sound_data_c` | `chunks`, `total_samples`, `request` |
| `timestamp_c` | `cpp/epi/timestamp.h:24` | Date and time | `sec`, `min`, `hour`, `day`, `month`, `year` |
| `s32array_c` : `array_c` | `cpp/epi/utility.h:29` | Integer list | - |
| `u32array_c` : `array_c` | `cpp/epi/utility.h:44` | Integer list | - |
| `strbox_c` | `cpp/epi/utility.h:60` | Block of packed strings | `strs`, `numstrs`, `data`, `datasize` |
| `strent_c` | `cpp/epi/utility.h:86` | Owned C string | `data` |
| `strlist_c` : `array_c` | `cpp/epi/utility.h:128` | List of `strent_c` | - |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `tga_type_e` | `cpp/epi/image_tga.cc:66` | `TGA_TYPE_INDEXED`, `TGA_TYPE_RGB`, `TGA_TYPE_BW`, `TGA_TYPE_RLE_INDEXED`, `TGA_TYPE_RLE_RGB`, `TGA_TYPE_RLE_BW` |
| `tga_flag_e` | `cpp/epi/image_tga.cc:78` | `TGA_FLAG_TOP_DOWN` |
| `mus_event_e` | `cpp/epi/mus_2_midi.cc:161` | `MUS_RELEASE_NOTE`, `MUS_PLAY_NOTE`, `MUS_PITCH_WHEEL`, `MUS_SYSTEM`, `MUS_CONTROLLER`, `MUS_SCORE_END` |
| `midi_event_e` | `cpp/epi/mus_2_midi.cc:189` | `MID_RELEASE_NOTE`, `MID_PLAY_NOTE`, `MID_KEY_PRESSURE`, `MID_CONTROLLER`, `MID_PROG_CHANGE`, `MID_CHAN_PRESSURE`, `MID_PITCH_WHEEL` |
| `access_e` | `cpp/epi/file.h:32` | `ACCESS_READ`, `ACCESS_WRITE`, `ACCESS_APPEND`, `ACCESS_BINARY` |
| `seek_e` | `cpp/epi/file.h:41` | `SEEKPOINT_START`, `SEEKPOINT_CURRENT`, `SEEKPOINT_END`, `SEEKPOINT_NUMTYPES` |
| `dummy_e` | `cpp/epi/fxp_fixed.h:37` | `DUMMY_E` |
| `image_data_flags_e` | `cpp/epi/image_data.h:25` | `IDF_NONE`, `IDF_ExtPalette` |
| `image_read_flags_e` | `cpp/epi/image_data.h:130` | `IRF_NONE`, `IRF_Round_POW2` |
| `sfx_buffer_mode_e` | `cpp/epi/sound_data.h:25` | `SBUF_Mono`, `SBUF_Stereo`, `SBUF_Interleaved` |

## 7. WAD and resources

Finds, caches and interprets the contents of WAD files, and calls the DEH and node converters, whose results are kept in the cache directory as `.hwa` and `.gwa` files.

17 files, 6,277 lines.

- **Uses:** DDF definitions (26), EPI library (16), Renderer (14), Engine core (8), DEH_EDGE (7), World and play simulation (5), glBSP (5), Platform layer (3), Menus and settings (3), RTS scripts (2), COAL bindings (1), Console (1)
- **Used by:** Renderer (14), Engine core (12), World and play simulation (9), Console (8), COAL bindings (3), Game flow and input (2), Sound and music (2), Menus and settings (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/dm_data.h` | 169 | Line/sector flags, lump order, patch format |
| `cpp/src/dm_structs.h` | 283 | On-disk WAD structures |
| `cpp/src/l_deh.cc`, `.h` | 197 | Calls DEH_EDGE |
| `cpp/src/l_glbsp.cc`, `.h` | 324 | Calls glBSP |
| `cpp/src/tinybsp.cc` | 980 | Small BSP node builder *(not compiled)* |
| `cpp/src/w_flat.cc`, `.h` | 478 | Flats, animation sequences |
| `cpp/src/w_model.cc`, `.h` | 279 | MD2 models and skins |
| `cpp/src/w_sprite.cc`, `.h` | 762 | Sprite frames and rotations |
| `cpp/src/w_texture.cc`, `.h` | 511 | TEXTURE1/2 and PNAMES |
| `cpp/src/w_wad.cc`, `.h` | 2,294 | WAD directory, lump cache, DDF/RTS loading order, HWA/GWA creation |

### Main data

- `data_files` lists the loaded files; `lumpinfo[]` is the merged directory, and later lumps override earlier ones.
- `W_CacheLumpNum` returns a pointer which stays valid until `W_DoneWithLump`. Each cached lump counts its users.
- `DDF_Readers[]` fixes the order in which the DDF lumps are read.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `ddf_reader_t` | `cpp/src/w_wad.cc:77` | DDF lump name and its reader function | `name`, `print_name`, `func()` |
| `data_file_c` | `cpp/src/w_wad.cc:114` | One loaded file: WAD, single lump, DDF, ... | `file_name`, `kind`, `file`, `sprite_lumps`, `flat_lumps`, `patch_lumps`, `colmap_lumps`, `tx_lumps`, `hires_lumps`, `level_markers`, `skin_markers`, `ddf_lumps[]`, `wadtex`, `deh_lump`, `coal_api`, `coal_huds`, `animated`, `switches`, `companion_gwa`, `dir_hash` |
| `raw_filename_c` | `cpp/src/w_wad.cc:188` | File waiting to be loaded | `filename`, `kind` |
| `lumpinfo_t` | `cpp/src/w_wad.cc:221` | Lump: position, size, file, kind | `name[]`, `position`, `size`, `file`, `sort_index`, `kind` |
| `lumpheader_t` | `cpp/src/w_wad.cc:256` | Cached lump with user count (LRU list) | `id`, `users`, `lumpindex`, `next`, `prev` |
| `wadtex_resource_c` | `cpp/src/w_wad.h:52` | Texture lumps of one WAD | `palette`, `pnames`, `texture1`, `texture2` |
| `texture_set_c` | `cpp/src/w_texture.cc:39` | Textures of one WAD | `textures`, `num_tex` |
| `texset_array_c` : `epi::array_c` | `cpp/src/w_texture.cc:53` | Textures of one WAD | - |
| `texpatch_t` | `cpp/src/w_texture.h:80` | Patch inside a texture | `originx`, `originy`, `patch` |
| `texturedef_t` | `cpp/src/w_texture.h:92` | Texture | `name[]`, `width`, `height`, `scale_x`, `scale_y`, `file`, `palette_lump`, `columnofs`, `patchcount`, `patches[]` |
| `spritedef_c` | `cpp/src/w_sprite.cc:46` | All frames of a sprite | `name[]`, `numframes`, `frames` |
| `spriteframe_c` | `cpp/src/w_sprite.h:43` | One frame with up to 16 rotations | `finished`, `rots`, `flip[]`, `images[]`, `is_weapon` |
| `modeldef_c` | `cpp/src/w_model.h:29` | Model with its skins | `name[]`, `model`, `skins[]` |
| `patch_t` | `cpp/src/dm_data.h:149` | Doom picture header | `width`, `height`, `leftoffset`, `topoffset`, `columnofs[]` |
| `raw_wad_header_t` | `cpp/src/dm_structs.h:26` | WAD header | `identification[]`, `num_entries`, `dir_start` |
| `raw_wad_entry_t` | `cpp/src/dm_structs.h:37` | WAD directory entry | `pos`, `size`, `name[]` |
| `raw_blockmap_header_t` | `cpp/src/dm_structs.h:48` | BLOCKMAP header | `x_origin`, `y_origin`, `x_blocks`, `y_blocks` |
| `raw_vertex_t` | `cpp/src/dm_structs.h:58` | VERTEXES / GL_VERT record | `x`, `y` |
| `raw_v2_vertex_t` | `cpp/src/dm_structs.h:64` | VERTEXES / GL_VERT record | `x`, `y` |
| `raw_linedef_t` | `cpp/src/dm_structs.h:71` | LINEDEFS record | `start`, `end`, `flags`, `special`, `tag`, `side_R`, `side_L` |
| `raw_hexen_linedef_t` | `cpp/src/dm_structs.h:83` | LINEDEFS record | `start`, `end`, `flags`, `special`, `args[]`, `side_R`, `side_L` |
| `raw_sidedef_t` | `cpp/src/dm_structs.h:96` | SIDEDEFS record | `x_offset`, `y_offset`, `upper_tex[]`, `lower_tex[]`, `mid_tex[]`, `sector` |
| `raw_sector_t` | `cpp/src/dm_structs.h:110` | SECTORS record | `floor_h`, `ceil_h`, `floor_tex[]`, `ceil_tex[]`, `light`, `special`, `tag` |
| `raw_thing_t` | `cpp/src/dm_structs.h:125` | THINGS record | `x`, `y`, `angle`, `type`, `options` |
| `raw_hexen_thing_t` | `cpp/src/dm_structs.h:136` | THINGS record | `tid`, `x`, `y`, `height`, `angle`, `type`, `options`, `special`, `args[]` |
| `raw_seg_t` | `cpp/src/dm_structs.h:153` | SEGS / GL_SEGS record | `start`, `end`, `angle`, `linedef`, `flip`, `dist` |
| `raw_gl_seg_t` | `cpp/src/dm_structs.h:165` | SEGS / GL_SEGS record | `start`, `end`, `linedef`, `side`, `partner` |
| `raw_v3_seg_t` | `cpp/src/dm_structs.h:179` | SEGS / GL_SEGS record | `start`, `end`, `linedef`, `side`, `partner` |
| `raw_bbox_t` | `cpp/src/dm_structs.h:194` | Node bounding box | `maxy`, `miny`, `minx`, `maxx` |
| `raw_node_t` | `cpp/src/dm_structs.h:202` | NODES / GL_NODES record | `x`, `y`, `dx`, `dy`, `bbox[]`, `children[]` |
| `raw_subsec_t` | `cpp/src/dm_structs.h:215` | SSECTORS / GL_SSECT record | `num`, `first` |
| `raw_v3_subsec_t` | `cpp/src/dm_structs.h:223` | SSECTORS / GL_SSECT record | `num`, `first` |
| `raw_v5_node_t` | `cpp/src/dm_structs.h:231` | NODES / GL_NODES record | `x`, `y`, `dx`, `dy`, `bbox[]`, `children[]` |
| `raw_patchdef_t` | `cpp/src/dm_structs.h:246` | TEXTURE1/2 record | `x_origin`, `y_origin`, `pname`, `stepdir`, `colormap` |
| `raw_texture_t` | `cpp/src/dm_structs.h:263` | TEXTURE1/2 record | `name[]`, `flags`, `scale_x`, `scale_y`, `width`, `height`, `column_dir`, `patch_count`, `patches[]` |
| `intersect_t` | `cpp/src/tinybsp.cc:132` | Crossing on the partition line | `v`, `along`, `dir` |
| `Compare_Intersect_pred` | `cpp/src/tinybsp.cc:148` | Sort order | - |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `lump_kind_e` | `cpp/src/w_wad.cc:206` | `LMKIND_Normal`, `LMKIND_Marker`, `LMKIND_WadTex`, `LMKIND_DDFRTS`, `LMKIND_TX`, `LMKIND_Colmap`, `LMKIND_Flat`, `LMKIND_Sprite`, `LMKIND_Patch`, `LMKIND_HiRes` |
| `filekind_e` | `cpp/src/w_wad.h:34` | `FLKIND_IWad`, `FLKIND_PWad`, `FLKIND_EWad`, `FLKIND_DWad`, `FLKIND_GWad`, `FLKIND_HWad`, `FLKIND_Lump`, `FLKIND_DDF`, `FLKIND_Demo`, `FLKIND_RTS`, `FLKIND_Deh` |
| `lumplist_e` | `cpp/src/w_wad.h:65` | `LMPLST_Sprites`, `LMPLST_Flats`, `LMPLST_Patches` |
| *(unnamed)* | `cpp/src/dm_data.h:47` | `ML_LABEL`, `ML_THINGS`, `ML_LINEDEFS`, `ML_SIDEDEFS`, `ML_VERTEXES`, `ML_SEGS`, `ML_SSECTORS`, `ML_NODES`, `ML_SECTORS`, `ML_REJECT`, `ML_BLOCKMAP`, `ML_BEHAVIOR` |
| *(unnamed)* | `cpp/src/dm_data.h:64` | `ML_GL_LABEL`, `ML_GL_VERT`, `ML_GL_SEGS`, `ML_GL_SSECT`, `ML_GL_NODES` |
| `lineflag_e` | `cpp/src/dm_data.h:77` | `MLF_Blocking`, `MLF_BlockMonsters`, `MLF_TwoSided`, `MLF_UpperUnpegged`, `MLF_LowerUnpegged`, `MLF_Secret`, `MLF_SoundBlock`, `MLF_DontDraw`, `MLF_Mapped`, `MLF_PassThru`, `MLF_ShootBlock`, `MLF_SightBlock`, ... (13 in all) |
| `sectorflag_e` | `cpp/src/dm_data.h:128` | `MSF_DamageMask`, `MSF_Secret`, `MSF_Friction`, `MSF_Push`, `MSF_NoSounds`, `MSF_QuietPlane` |

## 8. DDF definitions

Parsers for the text files that define the game: things, weapons, attacks, line and sector types, levels, sounds and so on. The results are global lists, which the whole engine reads by direct field access.

38 files, 19,616 lines.

- **Uses:** World and play simulation (118), EPI library (23), Platform layer (3), Engine core (3), Menus and settings (1)
- **Used by:** World and play simulation (30), WAD and resources (26), Menus and settings (19), Savegames (18), RTS scripts (16), Game flow and input (15), Engine core (13), HUD and automap (8), Renderer (7), Console (7), COAL bindings (5), Sound and music (3), Networking (2)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/ddf/anim.cc`, `.h` | 421 | `anims.ddf`: animated flats, textures and graphics |
| `cpp/ddf/attack.cc`, `.h` | 803 | `attacks.ddf`: attack types |
| `cpp/ddf/boom.cc` | 639 | BOOM compatibility: generalised line and sector types |
| `cpp/ddf/colormap.cc`, `.h` | 478 | `colmap.ddf`: colourmaps |
| `cpp/ddf/font.cc`, `.h` | 448 | `fonts.ddf`: fonts |
| `cpp/ddf/game.cc`, `.h` | 1,130 | `games.ddf`: episodes and intermission screens |
| `cpp/ddf/image.cc`, `.h` | 680 | `images.ddf`: user-defined images |
| `cpp/ddf/language.cc`, `.h` | 768 | `language.ldf`: translated text |
| `cpp/ddf/level.cc`, `.h` | 720 | `levels.ddf`: maps and finales |
| `cpp/ddf/line.cc`, `.h` | 2,780 | `lines.ddf`: line types; `line.h` also declares the sector types |
| `cpp/ddf/local.h` | 392 | Shared by the parsers only: tokeniser states, command tables, `DDF_FIELD` macros |
| `cpp/ddf/main.cc`, `.h` | 2,293 | Tokeniser, `#DEFINE`s, generic field parsers, error reporting |
| `cpp/ddf/playlist.cc`, `.h` | 406 | `playlist.ddf`: music entries |
| `cpp/ddf/sector.cc` | 634 | `sectors.ddf`: sector types |
| `cpp/ddf/sfx.cc`, `.h` | 502 | `sounds.ddf`: sound effects |
| `cpp/ddf/states.cc`, `.h` | 1,068 | State (frame) sequences and action names, for things and weapons |
| `cpp/ddf/style.cc`, `.h` | 679 | `styles.ddf`: menu and HUD styles |
| `cpp/ddf/switch.cc`, `.h` | 390 | `switch.ddf`: switch textures |
| `cpp/ddf/thing.cc`, `.h` | 3,218 | `things.ddf`: map objects ("mobjs") |
| `cpp/ddf/types.h` | 178 | Basic types: `angle_t`, `percent_t`, `lumpname_c`, `mobj_strref_c` |
| `cpp/ddf/weapon.cc`, `.h` | 989 | `weapons.ddf`: weapons |

### Main data

- One global list per file: `mobjtypes`, `weapondefs`, `atkdefs`, `linetypes`, `sectortypes`, `mapdefs`, `gamedefs`, `sfxdefs`, `playlist`, `imagedefs`, `fontdefs`, `styledefs`, `colourmaps`, `animdefs`, `switchdefs`, plus `language`.
- `states[]` holds the frames of all things and weapons. Things refer to it by index.
- Parser tables store the byte offset of each field in a dummy object (`DDF_FIELD`).
- Action tables store pointers to functions of the simulation, which is why DDF depends on it.
- After loading, the definitions are constant, except for the renderer caches in `colourmap_c`, `switchdef_c` and `dlight_info_c`, and names resolved on first use (`mobj_strref_c`).

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `ddf_bi_lang_c` | `cpp/ddf/language.cc:43` | Language table while parsing | `treehead`, `langnames`, `currlang`, `comp_langrefs`, `comp_langvalues` |
| `langentry_s` | `cpp/ddf/language.cc:56` | Node of the entry tree during parsing | `lang`, `ref`, `value`, `left`, `right`, `prev`, `next`, `lang_next` |
| `scroll_kludge_t` | `cpp/ddf/line.cc:216` | Names of scroll directions | `s`, `dir` |
| `define_c` | `cpp/ddf/main.cc:185` | A `#DEFINE` | `name`, `value` |
| `pick_fx_parser_t` | `cpp/ddf/thing.cc:1163` | Pickup effect name and parser | `name`, `num_pars`, `parser()` |
| `animdef_c` | `cpp/ddf/anim.h:32` | One animation | `name`, `type`, `pics`, `startname`, `endname`, `speed` |
| `animdef_container_c` : `epi::array_c` | `cpp/ddf/anim.h:72` | List of `animdef_c` | - |
| `atkdef_c` | `cpp/ddf/attack.h:76` | One attack: style, damage, projectile, sounds, range | `name`, `attackstyle`, `flags`, `initsound`, `sound`, `accuracy_slope`, `accuracy_angle`, `xoffset`, `yoffset`, `angle_offset`, `slope_offset`, `trace_angle`, `assault_speed`, `height`, `range`, `count`, `tooclose`, `berserk_mul`, `damage`, `attack_class`, `objinitstate`, `objinitstate_ref`, `notracechance`, `keepfirechance`, `atk_mobj`, `spawnedobj`, `spawnedobj_ref`, `spawn_limit`, `puff`, `puff_ref` |
| `atkdef_container_c` : `epi::array_c` | `cpp/ddf/attack.h:140` | List of `atkdef_c` | - |
| `colmapcache_t` | `cpp/ddf/colormap.h:41` | Loaded colourmap data (renderer cache inside a definition) | `data` |
| `colourmap_c` | `cpp/ddf/colormap.h:47` | One colourmap | `name`, `lump_name`, `start`, `length`, `special`, `gl_colour`, `font_colour`, `cache`, `analysis` |
| `colourmap_container_c` : `epi::array_c` | `cpp/ddf/colormap.h:85` | List of `colourmap_c` | - |
| `fontpatch_c` | `cpp/ddf/font.h:38` | Character range covered by patches | `next`, `char1`, `char2`, `patch1` |
| `fontdef_c` | `cpp/ddf/font.h:51` | One font | `name`, `type`, `patches`, `missing_patch`, `image_name` |
| `fontdef_container_c` : `epi::array_c` | `cpp/ddf/font.h:79` | List of `fontdef_c` | - |
| `wi_mapposdef_c` | `cpp/ddf/game.h:30` | Map location on the intermission screen | `name`, `x`, `y` |
| `wi_mapposdef_container_c` : `epi::array_c` | `cpp/ddf/game.h:51` | List of `wi_mapposdef_c` | - |
| `wi_framedef_c` | `cpp/ddf/game.h:69` | Frame of an intermission animation | `pic`, `tics`, `x`, `y` |
| `wi_framedef_container_c` : `epi::array_c` | `cpp/ddf/game.h:89` | List of `wi_framedef_c` | - |
| `wi_animdef_c` | `cpp/ddf/game.h:108` | Intermission animation | `type`, `level`, `frames` |
| `wi_animdef_container_c` : `epi::array_c` | `cpp/ddf/game.h:132` | List of `wi_animdef_c` | - |
| `gamedef_c` | `cpp/ddf/game.h:170` | One episode | `name`, `anims`, `mappos`, `background`, `splatpic`, `yah[]`, `bg_camera`, `music`, `percent`, `done`, `endmap`, `nextmap`, `accel_snd`, `frag_snd`, `firstmap`, `namegraphic`, `titlepics`, `titlemusic`, `titletics`, `special_music`, `lighting` |
| `gamedef_container_c` : `epi::array_c` | `cpp/ddf/game.h:219` | List of `gamedef_c` | - |
| `imagedef_c` | `cpp/ddf/image.h:94` | User-defined image | `name`, `belong`, `type`, `colour`, `builtin`, `info`, `format`, `special`, `x_offset`, `y_offset`, `fix_trans`, `scale`, `aspect` |
| `imagedef_container_c` : `epi::array_c` | `cpp/ddf/image.h:150` | List of `imagedef_c` | - |
| `language_c` | `cpp/ddf/language.h:31` | Selected language and its text | `choices`, `refs`, `values`, `current` |
| `map_finaledef_c` | `cpp/ddf/level.h:34` | Finale after a map | `text`, `text_back`, `text_flat`, `text_speed`, `text_wait`, `text_colmap`, `pics`, `picwait`, `docast`, `dobunny`, `music` |
| `mapdef_c` | `cpp/ddf/level.h:115` | One map: lump, sky, music, flags, exits, finales | `name`, `description`, `namegraphic`, `lump`, `sky`, `surround`, `music`, `partime`, `episode`, `episode_name`, `force_on`, `force_off`, `nextmapname`, `secretmapname`, `autotag`, `wistyle`, `f_pre`, `f_end` |
| `mapdef_container_c` : `epi::array_c` | `cpp/ddf/level.h:176` | List of `mapdef_c` | - |
| `extrafloordef_c` | `cpp/ddf/line.h:233` | Extrafloor behaviour of a line type | `type`, `control` |
| `movplanedef_c` | `cpp/ddf/line.h:252` | Moving floor/ceiling behaviour | `type`, `is_ceiling`, `speed_up`, `speed_down`, `destref`, `dest`, `otherref`, `other`, `tex`, `crush_damage`, `wait`, `prewait`, `sfxstart`, `sfxup`, `sfxdown`, `sfxstop`, `scroll_angle`, `scroll_speed`, `ignore_texture` |
| `sliding_door_c` | `cpp/ddf/line.h:344` | Sliding door behaviour | `type`, `speed`, `wait`, `see_through`, `distance`, `sfx_start`, `sfx_open`, `sfx_close`, `sfx_stop` |
| `donutdef_c` | `cpp/ddf/line.h:383` | Donut behaviour | `dodonut`, `d_sfxin`, `d_sfxinstop`, `d_sfxout`, `d_sfxoutstop` |
| `teleportdef_c` | `cpp/ddf/line.h:438` | Teleport behaviour | `teleport`, `inspawnobj`, `inspawnobj_ref`, `outspawnobj`, `outspawnobj_ref`, `delay`, `special` |
| `lightdef_c` | `cpp/ddf/line.h:501` | Light behaviour | `type`, `level`, `chance`, `darktime`, `brighttime`, `sync`, `step` |
| `ladderdef_c` | `cpp/ddf/line.h:536` | Ladder behaviour | `height` |
| `linetype_c` | `cpp/ddf/line.h:681` | One line type | `number`, `newtrignum`, `type`, `obj`, `keys`, `count`, `f`, `c`, `d`, `s`, `ladder`, `t`, `l`, `e_exit`, `hub_exit`, `s_xspeed`, `s_yspeed`, `scroll_parts`, `failedmessage`, `failed_sfx`, `use_colourmap`, `gravity`, `friction`, `viscosity`, `drag`, `ambient_sfx`, `activate_sfx`, `music`, `autoline`, `singlesided`, `ef`, `translucency`, `appear`, `special_flags`, `trigger_effect`, `line_effect`, `line_parts`, `sector_effect`, `portal_effect`, `slope_type`, `fx_color` |
| `linetype_container_c` : `epi::array_c` | `cpp/ddf/line.h:807` | List of `linetype_c`, with a lookup cache | `lookup_cache[]` |
| `sectortype_c` | `cpp/ddf/line.h:857` | One sector type | `number`, `secret`, `crush`, `hub`, `gravity`, `friction`, `viscosity`, `drag`, `f`, `c`, `l`, `damage`, `special_flags`, `e_exit`, `use_colourmap`, `ambient_sfx`, `splash_sfx`, `appear`, `push_speed`, `push_zspeed`, `push_angle` |
| `sectortype_container_c` : `epi::array_c` | `cpp/ddf/line.h:925` | List of `sectortype_c`, with a lookup cache | `lookup_cache[]` |
| `commandlist_t` | `cpp/ddf/local.h:74` | Parser table row: name, parse function, **byte offset of the field** | `name`, `parse_command()`, `offset`, `sub_comms` |
| `readinfo_t` | `cpp/ddf/local.h:108` | Describes one DDF file to the tokeniser: names and callbacks | `message`, `filename`, `lumpname`, `tag`, `memfile`, `memsize`, `entries_per_dot`, `start_entry()`, `parse_field()`, `finish_entry()`, `clear_all()` |
| `specflags_t` | `cpp/ddf/local.h:174` | Flag name and value | `name`, `flags`, `negative` |
| `actioncode_t` | `cpp/ddf/local.h:208` | Action name and its **C++ function pointer** | `actionname`, `action()`, `handle_arg()` |
| `state_starter_t` | `cpp/ddf/local.h:220` | State label that starts a sequence | `label`, `last_redir`, `offset` |
| `act_jump_info_t` | `cpp/ddf/main.h:71` | Argument of the JUMP action | `chance` |
| `act_become_info_t` | `cpp/ddf/main.h:84` | Argument of the BECOME action | `info`, `info_ref`, `start` |
| `pl_entry_c` | `cpp/ddf/playlist.h:55` | One music entry | `number`, `type`, `infotype`, `info` |
| `pl_entry_container_c` : `epi::array_c` | `cpp/ddf/playlist.h:81` | List of `pl_entry_c` | - |
| `sfx_t` | `cpp/ddf/sfx.h:36` | Reference to one or more sounds | `num`, `sounds[]` |
| `sfxdef_c` | `cpp/ddf/sfx.h:47` | One sound effect | `name`, `lump_name`, `file_name`, `normal`, `singularity`, `priority`, `volume`, `looping`, `precious`, `max_distance` |
| `sfxdef_container_c` : `epi::array_c` | `cpp/ddf/sfx.h:98` | List of `sfxdef_c` | - |
| `state_t` | `cpp/ddf/states.h:43` | One animation frame: sprite, tics, action, next state | `sprite`, `frame`, `bright`, `flags`, `tics`, `model_frame`, `label`, `action()`, `action_par`, `nextstate`, `jumpstate` |
| `state_range_t` | `cpp/ddf/states.h:80` | Block of consecutive states | `first`, `last` |
| `backgroundstyle_c` | `cpp/ddf/style.h:32` | Part of a style | `colour`, `translucency`, `image_name`, `scale`, `aspect` |
| `textstyle_c` | `cpp/ddf/style.h:51` | Part of a style | `colmap`, `translucency`, `font`, `scale`, `aspect` |
| `soundstyle_c` | `cpp/ddf/style.h:73` | Part of a style | `begin`, `end`, `select`, `back`, `error`, `move`, `slider` |
| `styledef_c` | `cpp/ddf/style.h:100` | One style | `name`, `bg`, `text[]`, `sounds`, `special` |
| `styledef_container_c` : `epi::array_c` | `cpp/ddf/style.h:140` | List of `styledef_c` | - |
| `switchcache_t` | `cpp/ddf/switch.h:33` | Resolved images (renderer cache inside a definition) | `image[]` |
| `switchdef_c` | `cpp/ddf/switch.h:39` | One switch | `name`, `on_name`, `off_name`, `on_sfx`, `off_sfx`, `time`, `cache` |
| `switchdef_container_c` : `epi::array_c` | `cpp/ddf/switch.h:70` | List of `switchdef_c` | - |
| `benefit_t` | `cpp/ddf/thing.h:402` | What a pickup gives (linked list) | `next`, `type`, `sub`, `amount`, `limit` |
| `pickup_effect_c` | `cpp/ddf/thing.h:442` | Extra effect of a pickup (linked list) | `next`, `type`, `sub`, `slot`, `time` |
| `condition_check_t` | `cpp/ddf/thing.h:520` | Condition of a line or script (linked list) | `next`, `negate`, `cond_type`, `sub`, `amount` |
| `label_offset_c` | `cpp/ddf/thing.h:559` | State label plus offset | `label`, `offset` |
| `damage_c` | `cpp/ddf/thing.h:577` | Damage amount, variation and pain states | `nominal`, `linear_max`, `error`, `delay`, `obituary`, `pain`, `death`, `overkill`, `no_armour` |
| `dlight_info_c` | `cpp/ddf/thing.h:674` | Dynamic light; `cache_data` belongs to the renderer | `type`, `shape`, `radius`, `colour`, `height`, `leaky`, `cache_data` |
| `weakness_info_c` | `cpp/ddf/thing.h:698` | Weak spot of a thing | `height[]`, `angle[]`, `classes`, `multiply`, `painchance` |
| `mobjtype_c` | `cpp/ddf/thing.h:721` | One thing type: states, physics, flags, sounds, attacks, pickups | `name`, `number`, `state_grp`, `spawn_state`, `idle_state`, `chase_state`, `pain_state`, `missile_state`, `melee_state`, `death_state`, `overkill_state`, `raise_state`, `res_state`, `meander_state`, `bounce_state`, `touch_state`, `gib_state`, `reload_state`, `reactiontime`, `painchance`, `spawnhealth`, `speed`, `float_speed`, `radius`, `height`, `step_size`, `mass`, `flags`, `extendedflags`, `hyperflags`, `explode_damage`, `explode_radius`, `lose_benefits`, `pickup_benefits`, `pickup_effects`, `pickup_message`, `initial_benefits`, `castorder`, `cast_title`, `respawntime`, `translucency`, `minatkchance`, `palremap`, `jump_delay`, `jumpheight`, `crouchheight`, `viewheight`, `shotheight`, `maxfall`, `fast`, `scale`, `aspect`, `bounce_speed`, `bounce_up`, `sight_slope`, `sight_angle`, `ride_friction`, `shadow_trans`, `seesound`, `attacksound`, `painsound`, `deathsound`, `overkill_sound`, `activesound`, `walksound`, `jump_sound`, `noway_sound`, `oof_sound`, `gasp_sound`, `fuse`, `reload_shots`, `armour_protect`, `armour_deplete`, `armour_class`, `side`, `playernum`, `yalign`, `model_skin`, `model_scale`, `model_aspect`, `model_bias`, `lung_capacity`, `gasp_start`, `choke_damage`, `bobbing`, `immunity`, `resistance`, `ghost`, `resist_multiply`, `resist_painchance`, `closecombat`, `rangeattack`, `spareattack`, `dlight[]`, `glow_type`, `weak`, `dropitem`, `dropitem_ref`, `blood`, `blood_ref`, `respawneffect`, `respawneffect_ref`, `spitspot`, `spitspot_ref` |
| `mobjtype_container_c` : `epi::array_c` | `cpp/ddf/thing.h:904` | List of `mobjtype_c`, with a lookup cache | `lookup_cache[]` |
| `lumpname_c` | `cpp/ddf/types.h:102` | Lump name of up to 8 characters | `data[]` |
| `mobj_strref_c` | `cpp/ddf/types.h:142` | Thing name, resolved to its definition on first use | `name`, `def` |
| `weapondef_c` | `cpp/ddf/weapon.h:54` | One weapon: attacks, ammo, states, sounds, zoom | `name`, `attack[]`, `ammo[]`, `ammopershot[]`, `clip_size[]`, `autofire[]`, `kick`, `state_grp`, `up_state`, `down_state`, `ready_state`, `empty_state`, `idle_state`, `attack_state[]`, `reload_state[]`, `discard_state[]`, `warmup_state[]`, `flash_state[]`, `crosshair`, `zoom_state`, `no_cheat`, `autogive`, `feedback`, `upgrade_weap`, `priority`, `dangerous`, `eject_attack`, `idle`, `engaged`, `hit`, `start`, `sound1`, `sound2`, `sound3`, `nothrust`, `bind_key`, `specials[]`, `zoom_fov`, `refire_inacc`, `show_clip`, `shared_clip`, `bobbing`, `swaying`, `idle_wait`, `idle_chance`, `model_skin`, `model_aspect`, `model_bias`, `model_forward`, `model_side` |
| `weapondef_container_c` : `epi::array_c` | `cpp/ddf/weapon.h:181` | List of `weapondef_c` | - |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `scrolldirs_e` | `cpp/ddf/line.cc:44` | `dir_none`, `dir_vert`, `dir_up`, `dir_horiz`, `dir_left` |
| `attackstyle_e` | `cpp/ddf/attack.h:34` | `ATK_NONE`, `ATK_PROJECTILE`, `ATK_SPAWNER`, `ATK_TRIPLESPAWNER`, `ATK_SPREADER`, `ATK_RANDOMSPREAD`, `ATK_SHOT`, `ATK_TRACKER`, `ATK_CLOSECOMBAT`, `ATK_SHOOTTOSPOT`, `ATK_SKULLFLY`, `ATK_SMARTPROJECTILE`, ... (14 in all) |
| `attackflags_e` | `cpp/ddf/attack.h:53` | `AF_None`, `AF_TraceSmoke`, `AF_KillFailedSpawn`, `AF_PrestepSpawn`, `AF_SpawnTelefrags`, `AF_NeedSight`, `AF_FaceTarget`, `AF_Player`, `AF_ForceAim`, `AF_AngledSpawn`, `AF_NoTriggerLines`, `AF_SilentToMon`, ... (14 in all) |
| `colourspecial_e` | `cpp/ddf/colormap.h:28` | `COLSP_None`, `COLSP_NoFlash`, `COLSP_Whiten` |
| `fonttype_e` | `cpp/ddf/font.h:29` | `FNTYP_UNSET`, `FNTYP_Patch`, `FNTYP_Image` |
| `animtype_e` | `cpp/ddf/game.h:111` | `WI_NORMAL`, `WI_LEVEL` |
| `lighting_model_e` | `cpp/ddf/game.h:150` | `LMODEL_Doom`, `LMODEL_Doomish`, `LMODEL_Flat`, `LMODEL_Vertex`, `LMODEL_Invalid` |
| `image_namespace_e` | `cpp/ddf/image.h:26` | `INS_Graphic`, `INS_Texture`, `INS_Flat`, `INS_Sprite` |
| `imagedata_type_e` | `cpp/ddf/image.h:38` | `IMGDT_Colour`, `IMGDT_Builtin`, `IMGDT_File`, `IMGDT_Lump` |
| `builtin_image_e` | `cpp/ddf/image.h:57` | `BLTIM_Quadratic`, `BLTIM_Linear`, `BLTIM_Shadow` |
| `image_special_e` | `cpp/ddf/image.h:65` | `IMGSP_None`, `IMGSP_NoAlpha`, `IMGSP_Mip`, `IMGSP_NoMip`, `IMGSP_Clamp`, `IMGSP_Smooth`, `IMGSP_NoSmooth`, `IMGSP_Crosshair` |
| `image_fix_trans_e` | `cpp/ddf/image.h:79` | `FIXTRN_None`, `FIXTRN_Blacken` |
| `L_image_format_e` | `cpp/ddf/image.h:86` | `LIF_PNG`, `LIF_JPEG`, `LIF_TGA` |
| `mapsettings_e` | `cpp/ddf/level.h:70` | `MPF_None`, `MPF_Jumping`, `MPF_Mlook`, `MPF_Cheats`, `MPF_ItemRespawn`, `MPF_FastParm`, `MPF_ResRespawn`, `MPF_StretchSky`, `MPF_True3D`, `MPF_Stomp`, `MPF_MoreBlood`, `MPF_Respawn`, ... (26 in all) |
| `intermission_style_e` | `cpp/ddf/level.h:105` | `WISTYLE_Doom`, `WISTYLE_None` |
| `trigger_e` | `cpp/ddf/line.h:34` | `line_none`, `line_shootable`, `line_walkable`, `line_pushable`, `line_manual`, `line_Any` |
| `trigacttype_e` | `cpp/ddf/line.h:47` | `trig_none`, `trig_player`, `trig_monster`, `trig_other`, `trig_nobot` |
| `heightref_e` | `cpp/ddf/line.h:59` | `REF_Absolute`, `REF_Current`, `REF_Surrounding`, `REF_LowestLoTexture`, `REF_Trigger`, `REF_MASK`, `REF_CEILING`, `REF_HIGHEST`, `REF_NEXT`, `REF_INCLUDE` |
| `movetype_e` | `cpp/ddf/line.h:77` | `mov_undefined`, `mov_Once`, `mov_MoveWaitReturn`, `mov_Continuous`, `mov_Plat`, `mov_Stairs`, `mov_Stop`, `mov_Toggle`, `mov_Elevator` |
| `keys_e` | `cpp/ddf/line.h:93` | `KF_NONE`, `KF_BlueCard`, `KF_YellowCard`, `KF_RedCard`, `KF_GreenCard`, `KF_BlueSkull`, `KF_YellowSkull`, `KF_RedSkull`, `KF_GreenSkull`, `KF_GoldKey`, `KF_SilverKey`, `KF_BrassKey`, ... (22 in all) |
| `exittype_e` | `cpp/ddf/line.h:138` | `EXIT_None`, `EXIT_Normal`, `EXIT_Secret`, `EXIT_Hub` |
| `when_appear_e` | `cpp/ddf/line.h:149` | `WNAP_None`, `WNAP_SkillLevel1`, `WNAP_SkillLevel2`, `WNAP_SkillLevel3`, `WNAP_SkillLevel4`, `WNAP_SkillLevel5`, `WNAP_Single`, `WNAP_Coop`, `WNAP_DeathMatch`, `WNAP_SkillBits`, `WNAP_NetBits` |
| `extrafloor_type_e` | `cpp/ddf/line.h:172` | `EXFL_None`, `EXFL_Present`, `EXFL_Thick`, `EXFL_Liquid`, `EXFL_SeeThrough`, `EXFL_Water`, `EXFL_Flooder`, `EXFL_NoShade`, `EXFL_SideUpper`, `EXFL_SideLower`, `EXFL_SideMidY`, `EXFL_BoomTex` |
| `extrafloor_control_e` | `cpp/ddf/line.h:225` | `EFCTL_None`, `EFCTL_Remove` |
| `default_e` | `cpp/ddf/line.h:259` | `DEFAULT_CeilingLine`, `DEFAULT_CeilingSect`, `DEFAULT_DonutFloor`, `DEFAULT_FloorLine`, `DEFAULT_FloorSect`, `DEFAULT_Numtypes` |
| `slidetype_e` | `cpp/ddf/line.h:321` | `SLIDE_None`, `SLIDE_Left`, `SLIDE_Right`, `SLIDE_Center` |
| `teleportspecial_e` | `cpp/ddf/line.h:418` | `TELSP_None`, `TELSP_Relative`, `TELSP_SameHeight`, `TELSP_SameSpeed`, `TELSP_SameOffset`, `TELSP_SameAbsDir`, `TELSP_Rotate`, `TELSP_Line`, `TELSP_Flipped`, `TELSP_Silent` |
| `lighttype_e` | `cpp/ddf/line.h:476` | `LITE_None`, `LITE_Set`, `LITE_Fade`, `LITE_FireFlicker`, `LITE_Glow`, `LITE_Flash`, `LITE_Strobe` |
| `line_effect_type_e` | `cpp/ddf/line.h:555` | `LINEFX_NONE`, `LINEFX_Translucency`, `LINEFX_VectorScroll`, `LINEFX_OffsetScroll`, `LINEFX_Scale`, `LINEFX_Skew`, `LINEFX_LightWall`, `LINEFX_UnblockThings`, `LINEFX_BlockShots`, `LINEFX_BlockSight` |
| `sector_effect_type_e` | `cpp/ddf/line.h:586` | `SECTFX_None`, `SECTFX_LightFloor`, `SECTFX_LightCeiling`, `SECTFX_ScrollFloor`, `SECTFX_ScrollCeiling`, `SECTFX_PushThings`, `SECTFX_ResetFloor`, `SECTFX_ResetCeiling`, `SECTFX_ScaleFloor`, `SECTFX_ScaleCeiling`, `SECTFX_AlignFloor`, `SECTFX_AlignCeiling`, ... (16 in all) |
| `portal_effect_type_e` | `cpp/ddf/line.h:622` | `PORTFX_None`, `PORTFX_Standard`, `PORTFX_Mirror`, `PORTFX_Camera` |
| `slope_type_e` | `cpp/ddf/line.h:633` | `SLP_NONE`, `SLP_DetailFloor`, `SLP_DetailCeiling` |
| `scroll_part_e` | `cpp/ddf/line.h:643` | `SCPT_None`, `SCPT_RightUpper`, `SCPT_RightMiddle`, `SCPT_RightLower`, `SCPT_LeftUpper`, `SCPT_LeftMiddle`, `SCPT_LeftLower`, `SCPT_LeftRevX`, `SCPT_LeftRevY` |
| `line_special_e` | `cpp/ddf/line.h:664` | `LINSP_None`, `LINSP_MustReach`, `LINSP_SwitchSeparate`, `LINSP_BackSector` |
| `sector_flag_e` | `cpp/ddf/line.h:832` | `SECSP_None`, `SECSP_WholeRegion`, `SECSP_Proportional`, `SECSP_PushAll`, `SECSP_PushConstant`, `SECSP_AirLess`, `SECSP_Swimming` |
| `readstatus_e` | `cpp/ddf/local.h:33` | `readstatus_invalid`, `waiting_tag`, `reading_tag`, `waiting_newdef`, `reading_newdef`, `reading_command`, `reading_data`, `reading_remark`, `reading_string` |
| `readchar_t` | `cpp/ddf/local.h:48` | `nothing`, `command_read`, `property_read`, `def_start`, `def_stop`, `remark_start`, `remark_stop`, `separator`, `string_start`, `string_stop`, `group_start`, `group_stop`, ... (16 in all) |
| `checkflag_result_e` | `cpp/ddf/local.h:188` | `CHKF_Unknown`, `CHKF_Positive`, `CHKF_Negative`, `CHKF_User` |
| `musictype_t` | `cpp/ddf/playlist.h:33` | `MUS_UNKNOWN`, `MUS_CD`, `MUS_MIDI`, `MUS_MUS`, `MUS_OGG`, `MUS_MP3`, `ENDOFMUSTYPES` |
| `musicinftype_e` | `cpp/ddf/playlist.h:45` | `MUSINF_UNKNOWN`, `MUSINF_TRACK`, `MUSINF_LUMP`, `MUSINF_FILE`, `ENDOFMUSINFTYPES` |
| `state_frame_flag_e` | `cpp/ddf/states.h:34` | `SFF_Weapon`, `SFF_Model`, `SFF_Unmapped` |
| `style_special_e` | `cpp/ddf/style.h:93` | `SYLSP_Tiled`, `SYLSP_TiledNoScale` |
| `mobjflag_t` | `cpp/ddf/thing.h:40` | `MF_SPECIAL`, `MF_SOLID`, `MF_SHOOTABLE`, `MF_NOSECTOR`, `MF_NOBLOCKMAP`, `MF_AMBUSH`, `MF_JUSTHIT`, `MF_JUSTATTACKED`, `MF_SPAWNCEILING`, `MF_NOGRAVITY`, `MF_DROPOFF`, `MF_PICKUP`, ... (28 in all) |
| `mobjextendedflag_t` | `cpp/ddf/thing.h:146` | `EF_EXPLODEIMMUNE`, `EF_LESSVIS`, `EF_NORESPAWN`, `EF_NOGRAVKILL`, `EF_DISLOYALTYPE`, `EF_OWNATTACKHURTS`, `EF_FIRSTCHECK`, `EF_TRIGGERHAPPY`, `EF_NEVERTARGET`, `EF_NOGRUDGE`, `EF_NORESURRECT`, `EF_BOUNCE`, ... (27 in all) |
| `mobjhyperflag_t` | `cpp/ddf/thing.h:247` | `HF_FORCEPICKUP`, `HF_SIDEIMMUNE`, `HF_SIDEGHOST`, `HF_ULTRALOYAL`, `HF_NOZBUFFER`, `HF_HOVER`, `HF_PUSHABLE`, `HF_POINT_FORCE`, `HF_PASSMISSILE`, `HF_INVULNERABLE`, `HF_VAMPIRE`, `HF_QUADRATIC_COMPAT`, ... (16 in all) |
| `benefit_type_e` | `cpp/ddf/thing.h:307` | `BENEFIT_None`, `BENEFIT_Ammo`, `BENEFIT_AmmoLimit`, `BENEFIT_Weapon`, `BENEFIT_Key`, `BENEFIT_Health`, `BENEFIT_Armour`, `BENEFIT_Powerup` |
| `ammotype_e` | `cpp/ddf/thing.h:321` | `AM_DontCare`, `AM_NoAmmo`, `AM_Bullet`, `AM_Shell`, `AM_Rocket`, `AM_Cell`, `AM_Pellet`, `AM_Nail`, `AM_Grenade`, `AM_Gas`, `AM_9`, `AM_10`, ... (19 in all) |
| `armour_type_e` | `cpp/ddf/thing.h:344` | `ARMOUR_Green`, `ARMOUR_Blue`, `ARMOUR_Purple`, `ARMOUR_Yellow`, `ARMOUR_Red`, `NUMARMOUR` |
| `power_type_e` | `cpp/ddf/thing.h:374` | `PW_Invulnerable`, `PW_Berserk`, `PW_PartInvis`, `PW_AcidSuit`, `PW_AllMap`, `PW_Infrared`, `PW_Jetpack`, `PW_NightVision`, `PW_Scuba`, `PW_Unused9`, `PW_Unused10`, `PW_Unused11`, ... (17 in all) |
| `pickup_effect_type_e` | `cpp/ddf/thing.h:432` | `PUFX_None`, `PUFX_PowerupEffect`, `PUFX_ScreenEffect`, `PUFX_SwitchWeapon`, `PUFX_KeepPowerup` |
| `condition_check_type_e` | `cpp/ddf/thing.h:470` | `COND_NONE`, `COND_Health`, `COND_Armour`, `COND_Key`, `COND_Weapon`, `COND_Powerup`, `COND_Ammo`, `COND_Jumping`, `COND_Crouching`, `COND_Swimming`, `COND_Attacking`, `COND_Rampaging`, ... (16 in all) |
| `default_e` | `cpp/ddf/thing.h:584` | `DEFAULT_Attack`, `DEFAULT_Mobj`, `DEFAULT_MobjChoke`, `DEFAULT_Sector`, `DEFAULT_Numtypes` |
| `glow_sector_type_e` | `cpp/ddf/thing.h:631` | `GLOW_None`, `GLOW_Floor`, `GLOW_Ceiling`, `GLOW_Wall` |
| `sprite_y_alignment_e` | `cpp/ddf/thing.h:640` | `SPYA_BottomUp`, `SPYA_Middle`, `SPYA_TopDown` |
| `dlight_type_e` | `cpp/ddf/thing.h:657` | `DLITE_None`, `DLITE_Modulate`, `DLITE_Add`, `DLITE_Compat_LIN`, `DLITE_Compat_QUAD` |
| `weapon_flag_e` | `cpp/ddf/weapon.h:35` | `WPSP_None`, `WPSP_SilentToMon`, `WPSP_Animated`, `WPSP_SwitchAway`, `WPSP_Trigger`, `WPSP_Fresh`, `WPSP_Manual`, `WPSP_Partial` |

## 9. DEH_EDGE

Converts DeHackEd and BEX patches into DDF and RTS text, written to a WAD file. It has its own copy of the original Doom tables, in the namespace `Deh_Edge`, and no dependency on the engine.

40 files, 16,859 lines.

- **Uses:** nothing
- **Used by:** WAD and resources (7)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/deh_edge/ammo.cc`, `.h` | 211 | Ammo changes |
| `cpp/deh_edge/attacks.cc`, `.h` | 428 | Writes attack DDF |
| `cpp/deh_edge/buffer.cc`, `.h` | 235 | Reads a patch from memory or file |
| `cpp/deh_edge/convert.cc`, `.h` | 234 | Dispatches the conversion |
| `cpp/deh_edge/dh_plugin.h` | 99 | Public plugin interface |
| `cpp/deh_edge/english.h` | 737 | Original Doom text strings |
| `cpp/deh_edge/frames.cc`, `.h` | 1,323 | State/frame changes and action mapping |
| `cpp/deh_edge/i_defs.h` | 90 | Includes and basic types |
| `cpp/deh_edge/info.cc`, `.h` | 1,740 | Original Doom state table |
| `cpp/deh_edge/main.cc` | 568 | Plugin entry points and startup |
| `cpp/deh_edge/misc.cc`, `.h` | 284 | Miscellaneous section (health, ammo limits, ...) |
| `cpp/deh_edge/mobj.cc`, `.h` | 4,507 | Original Doom thing table |
| `cpp/deh_edge/patch.cc`, `.h` | 1,359 | Parses DeHackEd and BEX patches |
| `cpp/deh_edge/rscript.cc`, `.h` | 275 | Writes RTS scripts (boss deaths, par times) |
| `cpp/deh_edge/sounds.cc`, `.h` | 755 | Original sound and music tables, and changes to them |
| `cpp/deh_edge/storage.cc`, `.h` | 192 | Remembers changed values so that they can be undone |
| `cpp/deh_edge/system.cc`, `.h` | 561 | Messages, errors, endianness |
| `cpp/deh_edge/text.cc`, `.h` | 808 | Text, sprite-name and language changes |
| `cpp/deh_edge/things.cc`, `.h` | 1,358 | Writes thing DDF |
| `cpp/deh_edge/util.cc`, `.h` | 351 | String and number helpers |
| `cpp/deh_edge/wad.cc`, `.h` | 357 | Writes the output WAD (HWA) |
| `cpp/deh_edge/weapons.cc`, `.h` | 387 | Writes weapon DDF |

### Main data

The tables `states`, `mobjinfo`, `weapon_info`, `S_sfx`, `S_music` and `lang_list` are changed in place by the patch, then compared with the originals to decide what to write.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `attackextra_t` | `cpp/deh_edge/attacks.cc:75` | Attack data not in the Doom tables | `mt_num`, `atk_type`, `atk_height`, `translucency`, `flags` |
| `memory_buffer_c` : `parse_buffer_api` | `cpp/deh_edge/buffer.cc:43` | Patch text in memory | `data`, `length`, `ptr` |
| `actioninfo_t` | `cpp/deh_edge/frames.cc:84` | Doom action to DDF action | `ddf_name`, `act_flags`, `atk_1`, `atk_2`, `bex_name` |
| `staterange_t` | `cpp/deh_edge/frames.cc:201` | States belonging to a thing | `obj_num`, `start1`, `end1`, `start2`, `end2` |
| `input_buffer_c` | `cpp/deh_edge/main.cc:56` | A patch waiting to be converted | `buf`, `infoname`, `is_lump` |
| `miscinfo_t` | `cpp/deh_edge/misc.cc:64` | Miscellaneous setting | `deh_name`, `minimum`, `var`, `affected_mobjs` |
| `storageitem_t` | `cpp/deh_edge/storage.cc:60` | Saved original values | `target`, `value` |
| `storagebox_t` | `cpp/deh_edge/storage.cc:67` | Saved original values | `next`, `prev`, `used`, `items[]` |
| `progress_info_t` | `cpp/deh_edge/system.cc:64` | Progress bar state | `low_perc`, `high_perc`, `cur_perc` |
| `langinfo_t` | `cpp/deh_edge/text.cc:95` | Text string and its replacement | `orig_text`, `ldf_name`, `deh_name`, `v166_index`, `new_text` |
| `flagname_t` | `cpp/deh_edge/things.cc:103` | Thing flag name | `flag`, `name`, `bex` |
| `playerinfo_t` | `cpp/deh_edge/things.cc:608` | Player start number | `name`, `num`, `remap` |
| `pickupitem_t` | `cpp/deh_edge/things.cc:666` | Pickup by sprite | `spr_num`, `benefit`, `par_num`, `amount`, `limit`, `ldf`, `sound` |
| `wadinfo_t` | `cpp/deh_edge/wad.cc:57` | WAD header | `id[]`, `numlumps`, `infotableofs` |
| `lump_t` | `cpp/deh_edge/wad.cc:68` | Lump of the output WAD | `data`, `filepos`, `size`, `name[]` |
| `parse_buffer_api` | `cpp/deh_edge/buffer.h:19` | Abstract patch reader | - |
| `dehconvfuncs_t` | `cpp/deh_edge/dh_plugin.h:34` | Callbacks to the host program | `fatal_error()`, `print_msg()`, `progress_bar()`, `progress_text()` |
| `state_t` | `cpp/deh_edge/info.h:415` | Doom state | `sprite`, `frame`, `tics`, `action`, `nextstate`, `misc1`, `misc2` |
| `statedyn_t` | `cpp/deh_edge/info.h:428` | Grouping of states for output | `group`, `gr_idx`, `gr_next` |
| `mobjinfo_t` | `cpp/deh_edge/mobj.h:285` | Doom thing definition | `name`, `doomednum`, `spawnstate`, `spawnhealth`, `seestate`, `seesound`, `reactiontime`, `attacksound`, `painstate`, `painchance`, `painsound`, `meleestate`, `missilestate`, `deathstate`, `xdeathstate`, `deathsound`, `speed`, `radius`, `height`, `mass`, `damage`, `activesound`, `flags`, `raisestate` |
| `musicinfo_t` | `cpp/deh_edge/sounds.h:22` | Doom music entry | `orig_name`, `ddf_num`, `new_name` |
| `sfxinfo_t` | `cpp/deh_edge/sounds.h:72` | Doom sound entry | `orig_name`, `singularity`, `priority`, `link`, `pitch`, `volume`, `new_name` |
| `spritename_t` | `cpp/deh_edge/text.h:19` | Sprite name and its replacement | `orig_name`, `new_name` |
| `fieldreference_t` | `cpp/deh_edge/things.h:36` | Patch field name and its target | `deh_name`, `var`, `field_type` |
| `weaponinfo_t` | `cpp/deh_edge/weapons.h:20` | Doom weapon definition | `ddf_name`, `ammo`, `ammo_per_shot`, `bind_key`, `priority`, `flags`, `upstate`, `downstate`, `readystate`, `atkstate`, `flashstate` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `object_kind_e` | `cpp/deh_edge/patch.cc:72` | `O_MOBJ`, `O_AMMO`, `O_WEAPON`, `O_FRAME`, `O_SOUND`, `O_SPRITE` |
| `sectionkind_e` | `cpp/deh_edge/patch.cc:686` | `DEH_THING`, `DEH_SOUND`, `DEH_FRAME`, `DEH_SPRITE`, `DEH_AMMO`, `DEH_WEAPON`, `DEH_PTR`, `DEH_CHEAT`, `DEH_MISC`, `BEX_HELPER`, `BEX_STRINGS`, `BEX_PARS`, ... (17 in all) |
| `ammotype_e` | `cpp/deh_edge/ammo.h:20` | `am_bullet`, `am_shell`, `am_cell`, `am_rocket`, `NUMAMMO`, `am_noammo` |
| `dehret_e` | `cpp/deh_edge/dh_plugin.h:55` | `DEH_OK`, `DEH_E_Unknown`, `DEH_E_BadArgs`, `DEH_E_NoFile`, `DEH_E_ParseError` |
| `actflags_e` | `cpp/deh_edge/frames.h:19` | `AF_EXPLODE`, `AF_KEENDIE`, `AF_LOOK`, `AF_DETONATE`, `AF_SPREAD`, `AF_CHASER`, `AF_FALLER`, `AF_RAISER`, `AF_FLASH`, `AF_MAKEDEAD`, `AF_FACE`, `AF_SPECIAL`, ... (15 in all) |
| `atkmethod_e` | `cpp/deh_edge/frames.h:44` | `RANGE`, `COMBAT`, `SPARE` |
| `spritenum_t` | `cpp/deh_edge/info.h:19` | `SPR_TROO`, `SPR_SHTG`, `SPR_PUNG`, `SPR_PISG`, `SPR_PISF`, `SPR_SHTF`, `SPR_SHT2`, `SPR_CHGG`, `SPR_CHGF`, `SPR_MISG`, `SPR_MISF`, `SPR_SAWG`, ... (141 in all) |
| `action_e` | `cpp/deh_edge/info.h:60` | `A_NULL`, `A_Light0`, `A_WeaponReady`, `A_Lower`, `A_Raise`, `A_Punch`, `A_ReFire`, `A_FirePistol`, `A_Light1`, `A_FireShotgun`, `A_Light2`, `A_FireShotgun2`, ... (88 in all) |
| `statenum_t` | `cpp/deh_edge/info.h:159` | `S_NULL`, `S_LIGHTDONE`, `S_PUNCH`, `S_PUNCHDOWN`, `S_PUNCHUP`, `S_PUNCH1`, `S_PUNCH2`, `S_PUNCH3`, `S_PUNCH4`, `S_PUNCH5`, `S_PISTOL`, `S_PISTOLDOWN`, ... (1001 in all) |
| `mobjflag_t` | `cpp/deh_edge/mobj.h:24` | `MF_SPECIAL`, `MF_SOLID`, `MF_SHOOTABLE`, `MF_NOSECTOR`, `MF_NOBLOCKMAP`, `MF_AMBUSH`, `MF_JUSTHIT`, `MF_JUSTATTACKED`, `MF_SPAWNCEILING`, `MF_NOGRAVITY`, `MF_DROPOFF`, `MF_PICKUP`, ... (31 in all) |
| `mobjtype_t` | `cpp/deh_edge/mobj.h:128` | `MT_PLAYER`, `MT_POSSESSED`, `MT_SHOTGUY`, `MT_VILE`, `MT_FIRE`, `MT_UNDEAD`, `MT_TRACER`, `MT_SMOKE`, `MT_FATSO`, `MT_FATSHOT`, `MT_CHAINGUY`, `MT_TROOP`, ... (153 in all) |
| `musictype_e` | `cpp/deh_edge/sounds.h:38` | `mus_None`, `mus_e1m1`, `mus_e1m2`, `mus_e1m3`, `mus_e1m4`, `mus_e1m5`, `mus_e1m6`, `mus_e1m7`, `mus_e1m8`, `mus_e1m9`, `mus_e2m1`, `mus_e2m2`, ... (69 in all) |
| `sfxtype_e` | `cpp/deh_edge/sounds.h:101` | `sfx_None`, `sfx_pistol`, `sfx_shotgn`, `sfx_sgcock`, `sfx_dshtgn`, `sfx_dbopn`, `sfx_dbcls`, `sfx_dbload`, `sfx_plasma`, `sfx_bfg`, `sfx_sawup`, `sfx_sawidl`, ... (115 in all) |
| `fieldtype_e` | `cpp/deh_edge/things.h:21` | `FT_ANY`, `FT_NONEG`, `FT_GTEQ1`, `FT_FRAME`, `FT_SOUND`, `FT_SPRITE`, `FT_SUBSPR`, `FT_AMMO`, `FT_BITS` |
| `weapontype_e` | `cpp/deh_edge/weapons.h:38` | `wp_fist`, `wp_pistol`, `wp_shotgun`, `wp_chaingun`, `wp_missile`, `wp_plasma`, `wp_bfg`, `wp_chainsaw`, `wp_supershotgun`, `NUMWEAPONS` |

## 10. glBSP

Builds GL nodes for a WAD and writes them to a GWA file. Plain C, no dependency on the engine. `cmdline/` is the stand-alone program.

24 files, 11,532 lines.

- **Uses:** nothing
- **Used by:** WAD and resources (5)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/glbsp/cmdline/display.c`, `.h` | 298 | Progress display of the stand-alone tool *(not compiled)* |
| `cpp/glbsp/cmdline/main.c` | 340 | `main` of the stand-alone tool *(not compiled)* |
| `cpp/glbsp/src/analyze.c`, `.h` | 1,191 | Finds unused and overlapping map parts, polyobjects, wall tips |
| `cpp/glbsp/src/blockmap.c`, `.h` | 663 | Builds BLOCKMAP |
| `cpp/glbsp/src/glbsp.c`, `.h` | 882 | Public interface and top-level driver |
| `cpp/glbsp/src/level.c`, `.h` | 2,149 | Loads a level, writes GL nodes |
| `cpp/glbsp/src/node.c`, `.h` | 1,378 | Recursive BSP build, subsector creation |
| `cpp/glbsp/src/reject.c`, `.h` | 251 | Builds REJECT |
| `cpp/glbsp/src/seg.c`, `.h` | 1,357 | Partition choice and seg splitting |
| `cpp/glbsp/src/structs.h` | 253 | On-disk WAD structures |
| `cpp/glbsp/src/system.c`, `.h` | 386 | Messages, errors, endianness |
| `cpp/glbsp/src/util.c`, `.h` | 392 | Memory and angle helpers |
| `cpp/glbsp/src/wad.c`, `.h` | 1,992 | Reads and writes WAD and GWA files |

### Main data

Some type names are the same as in the engine (`sector_t`, `seg_t`, `node_t`, ...) but the contents differ. The on-disk structures are repeated in `dm_structs.h`.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `eval_info_t` | `cpp/glbsp/src/seg.c:69` | Cost of a partition | `cost`, `splits`, `iffy`, `near_miss`, `real_left`, `real_right`, `mini_left`, `mini_right` |
| `nodebuildinfo_t` | `cpp/glbsp/src/glbsp.h:76` | Options of a run | `input_file`, `output_file`, `extra_files`, `factor`, `no_reject`, `no_progress`, `quiet`, `mini_warnings`, `force_hexen`, `pack_sides`, `fast`, `spec_version`, `load_all`, `no_normal`, `force_normal`, `gwa_mode`, `prune_sect`, `no_prune`, `merge_vert`, `skip_self_ref`, `window_fx`, `block_limit`, `missing_output`, `same_filenames` |
| `nodebuildcomms_t` | `cpp/glbsp/src/glbsp.h:123` | Messages between host and builder | `message`, `cancelled`, `total_small_warn`, `total_big_warn`, `build_pos`, `file_pos` |
| `nodebuildfuncs_t` | `cpp/glbsp/src/glbsp.h:149` | Callbacks to the host program | `fatal_error()`, `print_msg()`, `ticker()`, `display_open()`, `display_setTitle()`, `display_setBar()`, `display_setBarLimit()`, `display_setBarText()`, `display_close()` |
| `wall_tip_t` | `cpp/glbsp/src/level.h:34` | Wall direction at a vertex | `next`, `prev`, `angle`, `left`, `right` |
| `vertex_t` | `cpp/glbsp/src/level.h:52` | Vertex | `x`, `y`, `index`, `ref_count`, `equiv`, `tip_set`, `normal_dup` |
| `sector_t` | `cpp/glbsp/src/level.h:83` | Sector | `index`, `coalesce`, `has_polyobj`, `ref_count`, `floor_h`, `ceil_h`, `floor_tex[]`, `ceil_tex[]`, `light`, `special`, `tag`, `rej_group`, `rej_next`, `rej_prev`, `warned_facing`, `warned_unclosed` |
| `sidedef_t` | `cpp/glbsp/src/level.h:127` | Sidedef | `sector`, `x_offset`, `y_offset`, `upper_tex[]`, `lower_tex[]`, `mid_tex[]`, `index`, `ref_count`, `equiv`, `on_special` |
| `linedef_t` | `cpp/glbsp/src/level.h:159` | Linedef | `next`, `start`, `end`, `right`, `left`, `two_sided`, `is_precious`, `zero_len`, `self_ref`, `window_effect`, `flags`, `type`, `tag`, `specials[]`, `overlap`, `index` |
| `thing_t` | `cpp/glbsp/src/level.h:205` | Thing | `x`, `y`, `type`, `options`, `index` |
| `seg_t` | `cpp/glbsp/src/level.h:220` | Seg | `next`, `start`, `end`, `linedef`, `sector`, `side`, `partner`, `index`, `degenerate`, `block`, `psx`, `psy`, `pex`, `pey`, `pdx`, `pdy`, `p_length`, `p_angle`, `p_para`, `p_perp`, `source_line` |
| `subsec_t` | `cpp/glbsp/src/level.h:275` | Convex leaf | `seg_list`, `seg_count`, `index`, `mid_x`, `mid_y` |
| `bbox_t` | `cpp/glbsp/src/level.h:294` | Integer bounding box | `minx`, `miny`, `maxx`, `maxy` |
| `child_t` | `cpp/glbsp/src/level.h:302` | Node or subsector | `node`, `subsec`, `bounds` |
| `node_t` | `cpp/glbsp/src/level.h:314` | BSP node | `x`, `y`, `dx`, `dy`, `r`, `l`, `index`, `too_long` |
| `superblock_t` | `cpp/glbsp/src/level.h:334` | Quad-tree of segs, speeds up partition choice | `parent`, `x1`, `y1`, `x2`, `y2`, `subs[]`, `real_num`, `mini_num`, `segs` |
| `intersection_t` | `cpp/glbsp/src/seg.h:42` | Crossing on the partition line | `next`, `prev`, `vertex`, `along_dist`, `self_ref`, `before`, `after` |
| `raw_wad_header_t` | `cpp/glbsp/src/structs.h:31` | WAD header | `type[]`, `num_entries`, `dir_start` |
| `raw_wad_entry_t` | `cpp/glbsp/src/structs.h:43` | WAD directory entry | `start`, `length`, `name[]` |
| `raw_blockmap_header_t` | `cpp/glbsp/src/structs.h:55` | BLOCKMAP header | `x_origin`, `y_origin`, `x_blocks`, `y_blocks` |
| `raw_vertex_t` | `cpp/glbsp/src/structs.h:65` | VERTEXES / GL_VERT record | `x`, `y` |
| `raw_v2_vertex_t` | `cpp/glbsp/src/structs.h:71` | VERTEXES / GL_VERT record | `x`, `y` |
| `raw_linedef_t` | `cpp/glbsp/src/structs.h:78` | LINEDEFS record | `start`, `end`, `flags`, `type`, `tag`, `sidedef1`, `sidedef2` |
| `raw_hexen_linedef_t` | `cpp/glbsp/src/structs.h:90` | LINEDEFS record | `start`, `end`, `flags`, `type`, `specials[]`, `sidedef1`, `sidedef2` |
| `raw_sidedef_t` | `cpp/glbsp/src/structs.h:108` | SIDEDEFS record | `x_offset`, `y_offset`, `upper_tex[]`, `lower_tex[]`, `mid_tex[]`, `sector` |
| `raw_sector_t` | `cpp/glbsp/src/structs.h:122` | SECTORS record | `floor_h`, `ceil_h`, `floor_tex[]`, `ceil_tex[]`, `light`, `special`, `tag` |
| `raw_thing_t` | `cpp/glbsp/src/structs.h:137` | THINGS record | `x`, `y`, `angle`, `type`, `options` |
| `raw_hexen_thing_t` | `cpp/glbsp/src/structs.h:148` | THINGS record | `tid`, `x`, `y`, `height`, `angle`, `type`, `options`, `special`, `arg[]` |
| `raw_seg_t` | `cpp/glbsp/src/structs.h:175` | SEGS / GL_SEGS record | `start`, `end`, `angle`, `linedef`, `flip`, `dist` |
| `raw_gl_seg_t` | `cpp/glbsp/src/structs.h:187` | SEGS / GL_SEGS record | `start`, `end`, `linedef`, `side`, `partner` |
| `raw_v3_seg_t` | `cpp/glbsp/src/structs.h:198` | SEGS / GL_SEGS record | `start`, `end`, `linedef`, `side`, `partner` |
| `raw_bbox_t` | `cpp/glbsp/src/structs.h:209` | Node bounding box | `maxy`, `miny`, `minx`, `maxx` |
| `raw_node_t` | `cpp/glbsp/src/structs.h:217` | NODES / GL_NODES record | `x`, `y`, `dx`, `dy`, `b1`, `b2`, `right`, `left` |
| `raw_subsec_t` | `cpp/glbsp/src/structs.h:227` | SSECTORS / GL_SSECT record | `num`, `first` |
| `raw_v3_subsec_t` | `cpp/glbsp/src/structs.h:235` | SSECTORS / GL_SSECT record | `num`, `first` |
| `raw_v5_node_t` | `cpp/glbsp/src/structs.h:243` | NODES / GL_NODES record | `x`, `y`, `dx`, `dy`, `b1`, `b2`, `right`, `left` |
| `wad_t` | `cpp/glbsp/src/wad.h:33` | Open WAD | `kind`, `num_entries`, `dir_start`, `dir_head`, `dir_tail`, `current_level`, `level_names`, `num_level_names` |
| `level_t` | `cpp/glbsp/src/wad.h:60` | Level inside a WAD | `flags`, `children`, `buddy`, `soft_limit`, `hard_limit`, `v5_switch` |
| `lump_t` | `cpp/glbsp/src/wad.h:104` | Lump in an open WAD | `next`, `prev`, `name`, `start`, `new_start`, `length`, `space`, `flags`, `data`, `lev_info` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `displaytype_e` | `cpp/glbsp/src/glbsp.h:139` | `DIS_INVALID`, `DIS_BUILDPROGRESS`, `DIS_FILEPROGRESS`, `NUMOFGUITYPES` |
| `glbsp_ret_e` | `cpp/glbsp/src/glbsp.h:212` | `GLBSP_E_OK`, `GLBSP_E_Unknown`, `GLBSP_E_BadArgs`, `GLBSP_E_BadInfoFixed`, `GLBSP_E_ReadError`, `GLBSP_E_WriteError`, `GLBSP_E_Cancelled` |

## 11. COAL virtual machine

A small script language derived from QuakeC: compiler and bytecode interpreter. The engine uses it only through `vm_c` and `CreateVM`.

9 files, 4,068 lines.

- **Uses:** nothing
- **Used by:** COAL bindings (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/coal/burner.cc` | 218 | Stand-alone interpreter for testing *(not compiled)* |
| `cpp/coal/c_compile.cc`, `.h` | 2,054 | Compiler: tokeniser, expressions, code generation |
| `cpp/coal/c_execute.cc`, `.h` | 1,038 | Bytecode interpreter |
| `cpp/coal/c_local.h` | 364 | Opcodes, statements, functions and the concrete `real_vm_c` |
| `cpp/coal/c_memory.cc`, `.h` | 316 | Block allocator addressed by integer offsets |
| `cpp/coal/coal.h` | 78 | Public interface, `vm_c` |

### Main data

Script values are `double`. Strings are offsets into string memory. Global, string and code memory are `bmaster_c` allocators.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `opcode_t` | `cpp/coal/c_compile.cc:91` | Operator: token, priority, operand types | `name`, `op`, `priority`, `type_a`, `type_b`, `type_c` |
| `type_t` | `cpp/coal/c_compile.h:36` | Type of a script value | `type`, `aux_type`, `parm_num`, `parm_types[]` |
| `def_t` | `cpp/coal/c_compile.h:49` | Named variable, constant or function | `type`, `name`, `ofs`, `scope`, `flags`, `next` |
| `scope_c` | `cpp/coal/c_compile.h:73` | Names visible in one scope | `kind`, `names`, `def` |
| `compiling_c` | `cpp/coal/c_compile.h:94` | Compiler state | `source_file`, `source_line`, `function_line`, `asm_dump`, `parse_p`, `line_start`, `bracelevel`, `fol_level`, `token_buf[]`, `token_type`, `token_is_first`, `literal_buf[]`, `literal_type`, `literal_value[]`, `parm_names[]`, `error_count`, `global_scope`, `all_modules`, `all_types`, `all_literals`, `temporaries`, `scope`, `locals_end`, `last_statement` |
| `call_stack_c` | `cpp/coal/c_execute.h:27` | Return address | `s`, `func` |
| `execution_c` | `cpp/coal/c_execute.h:34` | Interpreter state: value stack and call stack | `s`, `func`, `tracing`, `stack[]`, `stack_depth`, `call_stack[]`, `call_depth` |
| `statement_t` | `cpp/coal/c_local.h:58` | One bytecode instruction | `op`, `line`, `a`, `b`, `c` |
| `function_t` | `cpp/coal/c_local.h:141` | Compiled or native function | `name`, `source_file`, `source_line`, `return_size`, `parm_num`, `parm_ofs[]`, `parm_size[]`, `locals_ofs`, `locals_size`, `locals_end`, `first_statement`, `last_statement` |
| `parse_error_x` | `cpp/coal/c_local.h:189` | Exception: syntax error | `foo` |
| `exec_error_x` | `cpp/coal/c_local.h:200` | Exception: script runtime error | `foo` |
| `reg_native_func_t` | `cpp/coal/c_local.h:210` | Native function by name | `name`, `func` |
| `real_vm_c` : `vm_c` | `cpp/coal/c_local.h:224` | The virtual machine | `printer`, `op_mem`, `global_mem`, `string_mem`, `temp_strings`, `functions`, `native_funcs`, `comp`, `exec` |
| `block_c` | `cpp/coal/c_memory.h:22` | Levels of the block allocator | `used`, `data[]` |
| `bgroup_c` | `cpp/coal/c_memory.h:33` | Levels of the block allocator | `pos`, `blocks[]` |
| `bmaster_c` | `cpp/coal/c_memory.h:52` | Levels of the block allocator | `pos`, `groups[]` |
| `vm_c` | `cpp/coal/coal.h:37` | Abstract VM interface used by the engine | - |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `token_e` | `cpp/coal/c_compile.h:25` | `tt_eof`, `tt_name`, `tt_punct`, `tt_literal`, `tt_error` |
| `def_flag_e` | `cpp/coal/c_compile.h:64` | `DF_Constant`, `DF_Temporary`, `DF_FreeTemp` |
| `etype_t` | `cpp/coal/c_local.h:41` | `ev_INVALID`, `ev_void`, `ev_string`, `ev_float`, `ev_vector`, `ev_entity`, `ev_field`, `ev_function`, `ev_module`, `ev_pointer` |
| *(unnamed)* | `cpp/coal/c_local.h:68` | `OP_NULL`, `OP_CALL`, `OP_RET`, `OP_PARM_F`, `OP_PARM_V`, `OP_IF`, `OP_IFNOT`, `OP_GOTO`, `OP_ERROR`, `OP_MOVE_F`, `OP_MOVE_V`, `OP_MOVE_S`, ... (51 in all) |

## 12. COAL bindings

Functions that COAL scripts can call. The HUD itself is a script: `coal_api.ec` and `coal_hud.ec` in `data/doom/`.

4 files, 1,815 lines.

- **Uses:** HUD and automap (24), Game flow and input (6), DDF definitions (5), Platform layer (4), WAD and resources (3), EPI library (3), Renderer (2), Menus and settings (2), Engine core (1), COAL virtual machine (1), Sound and music (1)
- **Used by:** Engine core (3), WAD and resources (1), Game flow and input (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/vm_coal.cc`, `.h` | 444 | Creates the VM, maths and utility functions, loads scripts |
| `cpp/src/vm_hud.cc` | 603 | HUD functions for scripts, draws the HUD |
| `cpp/src/vm_player.cc` | 768 | Player query functions for scripts |

### Main data

One virtual machine, `ui_vm`. The native functions have the form `void f(coal::vm_c *vm, int argc)`.

## 13. World and play simulation

The game world and everything that moves in it. This is the largest component and the one whose results must not change.

`r_defs.h` and `r_state.h` are listed here although their names belong to the renderer: they declare the world, which the simulation owns and the renderer reads.

30 files, 25,682 lines.

- **Uses:** DDF definitions (30), Game flow and input (28), Renderer (16), Engine core (10), WAD and resources (9), EPI library (9), RTS scripts (5), Sound and music (5), Platform layer (3), Menus and settings (3), HUD and automap (3), Console (3), Networking (2)
- **Used by:** DDF definitions (118), Savegames (39), Game flow and input (33), RTS scripts (18), Renderer (12), Menus and settings (8), Engine core (8), WAD and resources (5), HUD and automap (4), Console (4), Sound and music (2)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/p_action.cc`, `.h` | 3,764 | Action routines for things: attacks, chasing, spawning, sounds |
| `cpp/src/p_blockmap.cc`, `.h` | 1,441 | Blockmap, thing links, touch lists, path traversal |
| `cpp/src/p_bot.cc`, `.h` | 847 | Bots |
| `cpp/src/p_enemy.cc` | 696 | Monster movement and target search |
| `cpp/src/p_forces.cc` | 229 | Wind, current and point forces |
| `cpp/src/p_inter.cc` | 1,270 | Pickups, damage, death, obituaries |
| `cpp/src/p_lights.cc` | 380 | Sector lights, ambient sounds |
| `cpp/src/p_local.h` | 331 | Internal interface of the simulation |
| `cpp/src/p_map.cc` | 2,429 | Movement clipping, aiming, shooting, use, radius attacks |
| `cpp/src/p_maputl.cc` | 1,105 | Geometry helpers, line openings, sector gaps |
| `cpp/src/p_mobj.cc`, `.h` | 2,363 | Map objects: spawning, movement, physics, removal |
| `cpp/src/p_plane.cc` | 1,307 | Moving floors, ceilings, stairs, elevators, sliding doors |
| `cpp/src/p_setup.cc`, `.h` | 2,425 | Loads a level: map lumps, GL nodes, blockmap, reject |
| `cpp/src/p_sight.cc` | 637 | Line-of-sight checks |
| `cpp/src/p_spec.cc`, `.h` | 2,212 | Line and sector specials, scrollers, extrafloors |
| `cpp/src/p_switch.cc` | 260 | Switch textures and buttons |
| `cpp/src/p_telept.cc` | 347 | Teleporters |
| `cpp/src/p_tick.cc`, `.h` | 144 | Runs one simulation tic |
| `cpp/src/p_user.cc` | 1,077 | Player movement, view bobbing, powers, weapon choice |
| `cpp/src/p_weapon.cc`, `.h` | 1,782 | Weapon sprites, ammo, firing |
| `cpp/src/r_defs.h` | 542 | **World structures**: sector, line, side, seg, subsector, node |
| `cpp/src/r_state.h` | 94 | **World arrays** and the current view |

### Main data

- **World arrays** (allocated per level, sizes in `num...`): `vertexes`, `gl_vertexes`, `sectors`, `sides`, `lines`, `segs`, `subsectors`, `nodes`, `extrafloors`, `vertgaps`.
- **Map objects**: allocated one by one and linked from `mobjlisthead`. The order of this list is the order of thinking, so it affects gameplay.
- **Object references** (`source`, `target`, `tracer`, `supportobj`, `above_mo`, `below_mo`) are counted in `refcount`. Removed objects stay allocated until nothing refers to them.
- **Other links of an object**: blockmap (`bnext`), subsector (`snext`), dynamic light blockmap (`dlnext`) and touched sectors (`touch_node_t`).
- **Active movers**: lists of `plane_move_t`, `slider_move_t`, `light_t`, `button_t` and `force_t`.
- **Working data** of the current check is global: `tm_I`, `shoot_I`, `aim_I`, `sight_I`.

```text
mobj_t --subsector--> subsector_t --sector--> sector_t --floor/ceil--> surface_t --> image_c
   |                      |                      |
   |--info--> mobjtype_c  |--segs--> seg_t       |--lines[]--> line_t --side[2]--> side_t
   |--state--> state_t                |          |--bottom_ef/top_ef--> extrafloor_t
   |--player--> player_t              |--linedef, sidedef, partner
   '--touch_sectors--> touch_node_t <--touch_things-- sector_t
```

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `setposbsp_t` | `cpp/src/p_blockmap.cc:208` | Working data of the touch-list update | `thing`, `bbox[]` |
| `Compare_Intercept_pred` | `cpp/src/p_blockmap.cc:1022` | Sort order | - |
| `intercept_t` | `cpp/src/p_blockmap.h:54` | Line or thing crossed by a trace | `frac`, `thing`, `line` |
| `botcmd_t` | `cpp/src/p_bot.h:38` | Bot decision for one tic | `move_speed`, `move_angle`, `face_mobj`, `new_weapon`, `attack`, `second_attack`, `use`, `jump` |
| `bot_t` | `cpp/src/p_bot.h:57` | Bot state | `pl`, `confidence`, `patience`, `angle`, `weapon_count`, `move_count`, `use_count`, `last_x`, `last_y`, `strafedir`, `cmd` |
| `pickup_info_t` | `cpp/src/p_inter.cc:49` | Working data of a pickup | `list`, `lose_em`, `player`, `special`, `dropped`, `new_weap`, `new_ammo`, `got_it`, `keep_it`, `silent`, `no_ammo` |
| `ambientsfx_c` | `cpp/src/p_lights.cc:317` | Ambient sound of a sector | `sector`, `sfx`, `count` |
| `shoot_spot_info_t` | `cpp/src/p_local.h:169` | Targets of the boss brain | `number`, `targets` |
| `linelist_c` : `epi::array_c` | `cpp/src/p_local.h:250` | List of `line_t *` | - |
| `try_move_info_t` | `cpp/src/p_map.cc:54` | Working data of a move check (`tm_I`) | `mover`, `flags`, `extflags`, `x`, `y`, `z`, `bbox[]`, `sub`, `floorz`, `ceilnz`, `dropoff`, `above`, `below`, `line_which`, `line_count` |
| `shoot_trav_info_t` | `cpp/src/p_map.cc:104` | Working data of a shot or aim (`shoot_I`, `aim_I`) | `source`, `range`, `start_z`, `angle`, `slope`, `topslope`, `bottomslope`, `forced`, `damage`, `damtype`, `puff`, `prev_z`, `target` |
| `rds_atk_info_t` | `cpp/src/p_map.cc:1741` | Working data of a radius attack | `range`, `spot`, `source`, `damage`, `damtype`, `thrust`, `use_3d` |
| `spawnpoint_t` | `cpp/src/p_mobj.h:142` | Where and what to spawn | `x`, `y`, `z`, `angle`, `vertangle`, `info`, `flags`, `tag` |
| `position_c` | `cpp/src/p_mobj.h:164` | x, y, z | `x`, `y`, `z` |
| `dlight_state_t` | `cpp/src/p_mobj.h:170` | Current dynamic light of an object | `r`, `target`, `color`, `shader` |
| `mobj_s` : `position_c` | `cpp/src/p_mobj.h:184` | **One map object** (`mobj_t`), linked into 5 different lists | `info`, `angle`, `vertangle`, `radius`, `height`, `mom`, `subsector`, `props`, `floorz`, `ceilingz`, `dropoffz`, `speed`, `fuse`, `health`, `tics`, `tic_skip`, `state`, `next_state`, `flags`, `extendedflags`, `hyperflags`, `model_skin`, `model_last_frame`, `tag`, `movedir`, `movecount`, `reactiontime`, `threshold`, `player`, `lastlook`, `spawnpoint`, `origheight`, `visibility`, `vis_target`, `currentattack`, `spreadcount`, `validcount`, `refcount`, `source`, `target`, `tracer`, `supportobj`, `side`, `above_mo`, `below_mo`, `ride_dx`, `ride_dy`, `path_trigger`, `on_ladder`, `dlight`, `shot_count`, `tunnel_hash[]`, `lerp_num`, `lerp_pos`, `lerp_from`, `touch_sectors`, `next`, `prev`, `bnext`, `bprev`, `snext`, `sprev`, `dlnext`, `dlprev` |
| `iteminque_t` | `cpp/src/p_mobj.h:359` | Item waiting to respawn | `spawnpoint`, `time`, `next`, `prev` |
| `sight_info_t` | `cpp/src/p_sight.cc:55` | Working data of a sight check | `src`, `src_z`, `src_sub`, `dest`, `dest_z`, `dest_sub`, `angle`, `top_slope`, `bottom_slope`, `bbox[]`, `exfloors` |
| `wall_intercept_t` | `cpp/src/p_sight.cc:93` | Wall crossed by a sight line | `frac`, `sector` |
| `light_t` | `cpp/src/p_spec.h:41` | Active sector light | `type`, `sector`, `count`, `minlight`, `maxlight`, `direction`, `fade_count` |
| `button_t` | `cpp/src/p_spec.h:72` | Pressed switch waiting to reset | `line`, `where`, `bimage`, `btimer`, `off_sound` |
| `plane_move_t` | `cpp/src/p_spec.h:93` | Active floor or ceiling movement | `type`, `sector`, `is_ceiling`, `is_elevator`, `startheight`, `destheight`, `elev_height`, `speed`, `crush`, `direction`, `olddirection`, `tag`, `waited`, `sfxstarted`, `newspecial`, `new_image` |
| `slider_move_t` | `cpp/src/p_spec.h:123` | Active sliding door | `info`, `line`, `opening`, `target`, `line_len`, `direction`, `waited`, `sfxstarted`, `final_open` |
| `force_t` | `cpp/src/p_spec.h:148` | Active wind, current or point force | `is_point`, `is_wind`, `point`, `radius`, `magnitude`, `mag`, `sector` |
| `pspdef_t` | `cpp/src/p_weapon.h:51` | Weapon sprite: state and position | `state`, `next_state`, `tics`, `sx`, `sy`, `visibility`, `vis_target` |
| `playerweapon_t` | `cpp/src/p_weapon.h:80` | Owned weapon and its clips | `info`, `owned`, `flags`, `clip_size[]`, `model_skin` |
| `touch_node_t` | `cpp/src/r_defs.h:84` | Link between an object and a sector it touches | `mo`, `mo_next`, `mo_prev`, `sec`, `sec_next`, `sec_prev` |
| `region_properties_t` | `cpp/src/r_defs.h:102` | Light, gravity, friction, special of a vertical region | `lightlevel`, `colourmap`, `type`, `special`, `gravity`, `friction`, `viscosity`, `drag`, `push` |
| `surface_t` | `cpp/src/r_defs.h:138` | Texture and scrolling of a wall part, floor or ceiling | `image`, `translucency`, `x_mat`, `y_mat`, `offset`, `scroll`, `override_p` |
| `extrafloor_t` | `cpp/src/r_defs.h:164` | 3D floor inside a sector | `higher`, `lower`, `sector`, `top_h`, `bottom_h`, `top`, `bottom`, `p`, `ef_info`, `ef_line`, `ctrl_next` |
| `vgap_t` | `cpp/src/r_defs.h:208` | Vertical opening | `f`, `c` |
| `slope_plane_t` | `cpp/src/r_defs.h:215` | Sloped floor or ceiling (detail) | `x1`, `y1`, `dz1`, `x2`, `y2`, `dz2` |
| `sector_t` | `cpp/src/r_defs.h:229` | **Sector** | `f_h`, `c_h`, `floor`, `ceil`, `props`, `tag`, `exfloor_max`, `exfloor_used`, `exfloor_first`, `bottom_ef`, `top_ef`, `bottom_liq`, `top_liq`, `p`, `f_slope`, `c_slope`, `control_floors`, `floor_move`, `ceil_move`, `soundtraversed`, `sound_player`, `sfx_origin`, `linecount`, `lines`, `touch_things`, `glow_things`, `sky_h`, `max_gaps`, `sight_gap_num`, `sight_gaps`, `validcount`, `tag_next`, `tag_prev`, `subsectors` |
| `side_t` | `cpp/src/r_defs.h:329` | **Sidedef** | `top`, `middle`, `bottom`, `sector`, `midmask_offset` |
| `vertex_seclist_t` | `cpp/src/r_defs.h:357` | Sectors around a vertex | `num`, `sec[]` |
| `line_t` | `cpp/src/r_defs.h:368` | **Linedef** | `v1`, `v2`, `dx`, `dy`, `length`, `flags`, `tag`, `count`, `special`, `side[]`, `frontsector`, `backsector`, `bbox[]`, `slopetype`, `validcount`, `blocked`, `max_gaps`, `gap_num`, `gaps`, `slide_door`, `slider_move`, `portal_pair` |
| `subsector_t` | `cpp/src/r_defs.h:439` | **Convex leaf of the BSP** | `sec_next`, `sector`, `segs`, `thinglist`, `bbox`, `deep_ref` |
| `seg_t` | `cpp/src/r_defs.h:463` | **Wall segment of a subsector** | `v1`, `v2`, `angle`, `length`, `sub_next`, `partner`, `front_sub`, `back_sub`, `miniseg`, `offset`, `sidedef`, `linedef`, `side`, `frontsector`, `backsector`, `nb_sec[]` |
| `divline_t` | `cpp/src/r_defs.h:513` | Partition line | `x`, `y`, `dx`, `dy` |
| `node_t` | `cpp/src/r_defs.h:525` | **BSP node** | `div`, `div_len`, `children[]`, `bbox[]` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `exfloor_fit_e` | `cpp/src/p_local.h:220` | `EXFIT_Ok`, `EXFIT_StuckInCeiling`, `EXFIT_StuckInFloor`, `EXFIT_StuckInExtraFloor` |
| `check_sec_move_e` | `cpp/src/p_local.h:236` | `CHKMOV_Ok`, `CHKMOV_Crush`, `CHKMOV_Nope` |
| `dirtype_e` | `cpp/src/p_mobj.h:122` | `DI_EAST`, `DI_NORTHEAST`, `DI_NORTH`, `DI_NORTHWEST`, `DI_WEST`, `DI_SOUTHWEST`, `DI_SOUTH`, `DI_SOUTHEAST`, `DI_NODIR`, `DI_SLOWTURN`, `DI_FASTTURN`, `DI_WALKING`, ... (13 in all) |
| `move_result_e` | `cpp/src/p_plane.cc:39` | `RES_Ok`, `RES_Crushed`, `RES_PastDest`, `RES_Impossible` |
| `bwhere_e` | `cpp/src/p_spec.h:63` | `BWH_None`, `BWH_Top`, `BWH_Middle`, `BWH_Bottom` |
| `plane_dir_e` | `cpp/src/p_spec.h:83` | `DIRECTION_UP`, `DIRECTION_WAIT`, `DIRECTION_DOWN`, `DIRECTION_STASIS` |
| `psprnum_t` | `cpp/src/p_weapon.h:39` | `ps_weapon`, `ps_flash`, `ps_crosshair`, `ps_NOT_USED`, `NUMPSPRITES` |
| `playerweapon_flags_e` | `cpp/src/p_weapon.h:71` | `PLWEP_Removing` |
| `slopetype_t` | `cpp/src/r_defs.h:346` | `ST_HORIZONTAL`, `ST_VERTICAL`, `ST_POSITIVE`, `ST_NEGATIVE` |

## 14. RTS scripts

Radius trigger scripts (`rscript.rts` and WAD lumps): map scripts started by position, deaths, heights and so on.

6 files, 5,280 lines.

- **Uses:** World and play simulation (18), DDF definitions (16), HUD and automap (13), Game flow and input (11), Renderer (6), Engine core (5), EPI library (4), Platform layer (3), Sound and music (3), Savegames (2), Menus and settings (2), Console (1)
- **Used by:** Savegames (6), Game flow and input (6), World and play simulation (5), WAD and resources (2), Engine core (2), Menus and settings (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/rad_act.cc`, `.h` | 1,125 | Script actions |
| `cpp/src/rad_defs.h` | 650 | Script structures |
| `cpp/src/rad_pars.cc` | 2,355 | Script parser |
| `cpp/src/rad_trig.cc`, `.h` | 1,150 | Trigger state, tips, script menus |

### Main data

- `r_scripts` lists the parsed scripts, `active_triggers` those running on the current map.
- Each action is a `rts_state_t` with a function pointer and an untyped pointer to one of the `s_..._t` structures.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `s_tip_t` | `cpp/src/rad_defs.h:33` | Parameters of a script action | `tip_text`, `tip_ldf`, `tip_graphic`, `display_time`, `playsound`, `gfx_scale` |
| `s_tip_prop_t` | `cpp/src/rad_defs.h:52` | Parameters of a script action | `slot_num`, `x_pos`, `y_pos`, `left_just`, `color_name`, `translucency`, `time` |
| `s_show_menu_t` | `cpp/src/rad_defs.h:75` | Parameters of a script action | `use_ldf`, `title`, `options[]` |
| `s_menu_style_t` | `cpp/src/rad_defs.h:84` | Parameters of a script action | `style` |
| `s_jump_on_t` | `cpp/src/rad_defs.h:90` | Parameters of a script action | `labels[]` |
| `s_thing_t` | `cpp/src/rad_defs.h:99` | Parameters of a script action | `x`, `y`, `z`, `angle`, `slope`, `tag`, `appear`, `thing_name`, `thing_type`, `ambush`, `spawn_effect` |
| `s_damagep_t` | `cpp/src/rad_defs.h:127` | Parameters of a script action | `damage_amount` |
| `s_healp_t` | `cpp/src/rad_defs.h:135` | Parameters of a script action | `limit`, `heal_amount` |
| `s_armour_t` | `cpp/src/rad_defs.h:144` | Parameters of a script action | `type`, `limit`, `armour_amount` |
| `s_benefit_t` | `cpp/src/rad_defs.h:154` | Parameters of a script action | `benefit`, `lose_it` |
| `s_damage_monsters_t` | `cpp/src/rad_defs.h:163` | Parameters of a script action | `thing_name`, `thing_type`, `thing_tag`, `damage_amount` |
| `s_skill_t` | `cpp/src/rad_defs.h:178` | Parameters of a script action | `skill`, `respawn`, `fastmonsters` |
| `s_gotomap_t` | `cpp/src/rad_defs.h:188` | Parameters of a script action | `map_name`, `skip_all`, `is_hub`, `tag` |
| `s_sound_t` | `cpp/src/rad_defs.h:208` | Parameters of a script action | `kind`, `x`, `y`, `z`, `sfx` |
| `s_music_t` | `cpp/src/rad_defs.h:221` | Parameters of a script action | `playnum`, `looping` |
| `s_movesector_t` | `cpp/src/rad_defs.h:233` | Parameters of a script action | `tag`, `secnum`, `is_ceiling`, `relative`, `value` |
| `s_lightsector_t` | `cpp/src/rad_defs.h:252` | Parameters of a script action | `tag`, `secnum`, `relative`, `value` |
| `s_enabler_t` | `cpp/src/rad_defs.h:268` | Parameters of a script action | `script_name`, `tag`, `new_disabled` |
| `s_lineactivator_t` | `cpp/src/rad_defs.h:282` | Parameters of a script action | `typenum`, `tag` |
| `s_lineunblocker_t` | `cpp/src/rad_defs.h:294` | Parameters of a script action | `tag` |
| `s_jump_t` | `cpp/src/rad_defs.h:303` | Parameters of a script action | `label`, `cache_state`, `random_chance` |
| `s_exit_t` | `cpp/src/rad_defs.h:320` | Parameters of a script action | `exittime`, `is_secret` |
| `s_changetex_t` | `cpp/src/rad_defs.h:352` | Parameters of a script action | `what`, `texname[]`, `tag`, `subtag` |
| `s_thing_event_t` | `cpp/src/rad_defs.h:372` | Parameters of a script action | `thing_name`, `thing_type`, `thing_tag`, `label`, `offset` |
| `rts_state_t` | `cpp/src/rad_defs.h:389` | One action of a script, with its function pointer | `next`, `prev`, `tics`, `action()`, `param`, `label` |
| `rts_path_t` | `cpp/src/rad_defs.h:411` | Path to a following script | `next`, `name`, `cached_scr` |
| `s_ondeath_t` | `cpp/src/rad_defs.h:425` | Condition that starts a script | `next`, `thing_name`, `thing_type`, `threshhold`, `cached_info` |
| `s_onheight_t` | `cpp/src/rad_defs.h:446` | Condition that starts a script | `next`, `is_ceil`, `z1`, `z2`, `sec_num`, `cached_sector` |
| `s_wait_until_dead_t` | `cpp/src/rad_defs.h:469` | Parameters of a script action | `tag`, `mon_names[]` |
| `rad_script_t` | `cpp/src/rad_defs.h:483` | One script as parsed | `next`, `prev`, `mapid`, `appear`, `min_players`, `max_players`, `x`, `y`, `z`, `rad_x`, `rad_y`, `rad_z`, `script_name`, `tag`, `absolute_req_players`, `tagged_disabled`, `tagged_use`, `tagged_independent`, `tagged_immediate`, `repeat_count`, `repeat_delay`, `boss_trig`, `height_trig`, `cond_trig`, `next_in_path`, `next_path_total`, `path_event_label`, `path_event_offset`, `first_state`, `last_state`, `crc` |
| `rad_trigger_t` | `cpp/src/rad_defs.h:555` | Running copy of a script on the map | `next`, `prev`, `tag_next`, `tag_prev`, `info`, `disabled`, `activated`, `acti_players`, `repeats_left`, `repeat_delay`, `state`, `wait_tics`, `tip_slot`, `menu_style_name`, `menu_result`, `sfx_origin`, `wud_tag`, `wud_count`, `last_con_message` |
| `drawtip_t` | `cpp/src/rad_defs.h:614` | Tip on the screen | `p`, `delay`, `dirty`, `tip_text`, `tip_graphic`, `playsound`, `scale`, `color`, `fade_time`, `fade_target` |
| `define_t` | `cpp/src/rad_pars.cc:40` | Script `#DEFINE` | `next`, `name`, `value` |
| `rts_parser_t` | `cpp/src/rad_pars.cc:50` | Command name and parser | `level`, `name`, `min_pars`, `max_pars`, `parser()` |
| `rts_menu_c` | `cpp/src/rad_trig.cc:74` | Script menu on the screen | `trigger`, `style`, `title`, `choices` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `s_sound_kind_e` | `cpp/src/rad_defs.h:201` | `PSOUND_Normal`, `PSOUND_BossMan` |
| `changetex_type_e` | `cpp/src/rad_defs.h:331` | `CHTEX_RightUpper`, `CHTEX_RightMiddle`, `CHTEX_RightLower`, `CHTEX_LeftUpper`, `CHTEX_LeftMiddle`, `CHTEX_LeftLower`, `CHTEX_Sky`, `CHTEX_Floor`, `CHTEX_Ceiling` |

## 15. Savegames

Saves and loads games. The file is self-describing: it contains the names and types of all fields, so old saves can still be read. See `docs/tech/save_sys.txt`; that document mentions LZO, but the code uses zlib.

12 files, 7,542 lines.

- **Uses:** World and play simulation (39), DDF definitions (18), EPI library (14), Game flow and input (7), RTS scripts (6), Engine core (5), Renderer (3), Platform layer (3), Menus and settings (1)
- **Used by:** Game flow and input (23), Menus and settings (7), RTS scripts (2), Engine core (2)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/sv_chunk.cc`, `.h` | 983 | Chunk file layer: markers, zlib compression, XOR, CRC |
| `cpp/src/sv_dump.cc` | 390 | Savegame dump for debugging *(not compiled)* |
| `cpp/src/sv_glob.cc` | 570 | Global chunk: map, game flags, definition checksums, screenshot |
| `cpp/src/sv_level.cc` | 1,089 | Vertices, surfaces, sectors, lines, extrafloors |
| `cpp/src/sv_load.cc` | 473 | Loading: top level |
| `cpp/src/sv_main.cc`, `.h` | 946 | Field and array descriptors, shared get/put functions |
| `cpp/src/sv_misc.cc` | 1,348 | Buttons, lights, triggers, tips, moving planes, sliders |
| `cpp/src/sv_mobj.cc` | 827 | Map objects, spawn points, item respawn queue |
| `cpp/src/sv_play.cc` | 727 | Players, weapons, ammo, weapon sprites |
| `cpp/src/sv_save.cc` | 189 | Saving: top level |

### Main data

- One `savestruct_t` and one `savearray_t` per saved type, in the lists `sv_known_structs` and `sv_known_arrays`.
- Fields are found through their offset in a dummy object (`sv_dummy_player` and others).
- Pointers are saved as array indexes, definitions and states by name.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `chunk_t` | `cpp/src/sv_chunk.cc:63` | Open chunk | `s_mark[]`, `e_mark[]`, `start`, `end`, `pos` |
| `global_command_t` | `cpp/src/sv_glob.cc:51` | Variable of the global chunk, by offset | `name`, `parse_func()`, `stringify_func()`, `offset_p` |
| `savefieldtype_t` | `cpp/src/sv_main.h:61` | Kind, size and struct/array name of a field | `kind`, `size`, `name` |
| `savefield_t` | `cpp/src/sv_main.h:95` | Field: **offset in a dummy struct**, name, type, get/put functions | `offset_p`, `field_name`, `count`, `type`, `field_get()`, `field_put()`, `known_field` |
| `savestruct_t` | `cpp/src/sv_main.h:134` | Structure in the savegame | `next`, `struct_name`, `marker`, `fields`, `dummy_base`, `define_me`, `counterpart` |
| `savearray_t` | `cpp/src/sv_main.h:164` | Array in the savegame, with functions to count, get and create elements | `next`, `array_name`, `sdef`, `define_me`, `allow_hub`, `count_elems()`, `get_elem()`, `create_elems()`, `finalise_elems()`, `counterpart`, `loaded_size` |
| `crc_check_t` | `cpp/src/sv_main.h:251` | Checksum of definitions or map data | `count`, `crc` |
| `saveglobals_t` | `cpp/src/sv_main.h:263` | Contents of the global chunk | `game`, `level`, `flags`, `hub_tag`, `hub_first`, `level_time`, `exit_time`, `p_random`, `total_kills`, `total_items`, `total_secrets`, `console_player`, `skill`, `netgame`, `sky_image`, `description`, `desc_date`, `mapsector`, `mapline`, `mapthing`, `rscript`, `ddfatk`, `ddfgame`, `ddflevl`, `ddfline`, `ddfsect`, `ddfmobj`, `ddfweap`, `view_pixels`, `view_width`, `view_height`, `wad_num`, `wad_names`, `players[]` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `savefieldkind_e` | `cpp/src/sv_main.h:51` | `SFKIND_Invalid`, `SFKIND_Numeric`, `SFKIND_Index`, `SFKIND_String`, `SFKIND_Struct` |

## 16. Game flow and input

Starts and ends levels, manages players, turns input into player commands, and shows the intermission and finale. Demos are not implemented: the cases `ga_playdemo` and `ga_recorddemo` do nothing.

12 files, 6,280 lines.

- **Uses:** World and play simulation (33), Savegames (23), HUD and automap (23), DDF definitions (15), Renderer (10), Menus and settings (7), Engine core (7), RTS scripts (6), Platform layer (6), Sound and music (6), Console (5), Networking (3), EPI library (3), WAD and resources (2), COAL bindings (1)
- **Used by:** Menus and settings (61), World and play simulation (28), Engine core (17), Console (13), RTS scripts (11), Savegames (7), COAL bindings (6), HUD and automap (6), Sound and music (5), Renderer (4), Networking (4), Platform layer (2)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/e_event.h` | 72 | Input event type |
| `cpp/src/e_input.cc`, `.h` | 943 | Turns input events into `ticcmd_t` |
| `cpp/src/e_player.cc`, `.h` | 1,202 | Player creation, starts, rebirth, body queue |
| `cpp/src/e_ticcmd.h` | 121 | Per-tic player command |
| `cpp/src/f_finale.cc`, `.h` | 855 | Text screens, cast call, final pictures |
| `cpp/src/f_interm.cc`, `.h` | 1,688 | Intermission (statistics, map screen) |
| `cpp/src/g_game.cc`, `.h` | 1,399 | Game actions, level start and end, new/load/save game |

### Main data

- `players[MAXPLAYERS]`, `consoleplayer`, `displayplayer`, `numplayers`.
- `gameaction` holds the action to carry out at the next tic, `gamestate` the current screen.
- `currmap`, `gameskill`, `deathmatch`, `level_flags`.
- `ticcmd_t` is the only way from input into the simulation.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `newgame_params_c` | `cpp/src/g_game.h:70` | Everything needed to start a game | `skill`, `deathmatch`, `map`, `random_seed`, `total_players`, `players[]`, `nodes[]`, `flags` |
| `playerammo_t` | `cpp/src/e_player.h:115` | Ammo count and limit | `num`, `max` |
| `player_t` | `cpp/src/e_player.h:138` | **One player**: body, view, health, weapons, ammo, powers, input buffers | `pnum`, `cmd`, `playerstate`, `playerflags`, `mo`, `playername[]`, `actual_speed`, `viewz`, `viewheight`, `deltaviewheight`, `std_viewheight`, `bob`, `kick_offset`, `zoom_fov`, `health`, `armours[]`, `armour_types[]`, `totalarmour`, `powers[]`, `keep_powers`, `cards`, `ready_wp`, `pending_wp`, `weapons[]`, `key_choices[]`, `avail_weapons[]`, `ammo[]`, `attackdown[]`, `usedown`, `actiondown[]`, `cheats`, `refire`, `frags`, `totalfrags`, `killcount`, `itemcount`, `secretcount`, `leveltime`, `damagecount`, `bonuscount`, `attacker`, `damage_pain`, `extralight`, `flash`, `effect_colourmap`, `effect_left`, `psprites[]`, `action_psp`, `jumpwait`, `idlewait`, `splashwait`, `air_in_lungs`, `underwater`, `swimming`, `wet_feet`, `grin_count`, `attackdown_count`, `face_index`, `face_count`, `remember_atk[]`, `weapon_last_frame`, `consistency[]`, `in_cmds[]`, `out_cmds[]`, `in_tic`, `node`, `builder()`, `build_data` |
| `specialkey_t` | `cpp/src/e_input.cc:686` | Key code and name | `key`, `name` |
| `event_t` | `cpp/src/e_event.h:45` | Input event | `type`, `value` |
| `ticcmd_t` | `cpp/src/e_ticcmd.h:35` | Player command for one tic | `angleturn`, `mlookturn`, `consistency`, `player_idx`, `forwardmove`, `sidemove`, `upwardmove`, `buttons`, `extbuttons`, `chatchar`, `unused2`, `unused3` |
| `wi_mappos_c` | `cpp/src/f_interm.cc:194` | Runtime state of the intermission | `info`, `done` |
| `wi_frame_c` | `cpp/src/f_interm.cc:208` | Runtime state of the intermission | `info`, `image` |
| `wi_anim_c` | `cpp/src/f_interm.cc:223` | Runtime state of the intermission | `info`, `frames`, `numframes`, `count`, `frameon` |
| `wi_c` | `cpp/src/f_interm.cc:288` | Runtime state of the intermission | `anims`, `numanims`, `mappos`, `nummappos`, `gamedef` |
| `wistats_t` | `cpp/src/f_interm.h:44` | Statistics shown between levels | `level`, `cur`, `next`, `kills`, `items`, `secret`, `partime` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `gameaction_e` | `cpp/src/g_game.h:41` | `ga_nothing`, `ga_newgame`, `ga_loadlevel`, `ga_loadgame`, `ga_savegame`, `ga_playdemo`, `ga_recorddemo`, `ga_intermission`, `ga_finale`, `ga_endgame` |
| `playerstate_e` | `cpp/src/e_player.h:72` | `PST_LIVE`, `PST_DEAD`, `PST_REBORN` |
| `playerflag_e` | `cpp/src/e_player.h:87` | `PFL_Zero`, `PFL_Console`, `PFL_Display`, `PFL_Bot`, `PFL_Network`, `PFL_Demo`, `PFL_NOPLAYER` |
| `cheat_t` | `cpp/src/e_player.h:105` | `CF_NOCLIP`, `CF_GODMODE` |
| `weapon_selection_e` | `cpp/src/e_player.h:125` | `WPSEL_NoChange`, `WPSEL_None` |
| `evtype_t` | `cpp/src/e_event.h:36` | `ev_keydown`, `ev_keyup`, `ev_mouse` |
| `buttoncode_e` | `cpp/src/e_ticcmd.h:72` | `BT_ATTACK`, `BT_USE`, `BT_CHANGE`, `BT_WEAPONMASK`, `BT_WEAPONSHIFT` |
| `extbuttoncode_e` | `cpp/src/e_ticcmd.h:99` | `EBT_CENTER`, `EBT_SECONDATK`, `EBT_ZOOM`, `EBT_RELOAD`, `EBT_ACTION1`, `EBT_ACTION2` |
| `sp_state_e` | `cpp/src/f_interm.cc:1135` | `sp_paused`, `sp_kills`, `sp_items`, `sp_scrt`, `sp_time`, `sp_end` |
| `stateenum_t` | `cpp/src/f_interm.h:33` | `NoState`, `StatCount`, `ShowNextLoc` |
| `finalestage_e` | `cpp/src/f_finale.cc:61` | `f_text`, `f_pic`, `f_bunny`, `f_cast`, `f_done` |

## 17. Networking

Schedules game tics. Multiplayer over a network does not work in this version: socket startup is an empty function, both link files are disabled, and nothing ever sets `netgame`. Only `n_network.cc` has an effect.

10 files, 1,834 lines.

- **Uses:** Platform layer (5), Game flow and input (4), DDF definitions (2), Menus and settings (1), Engine core (1), Console (1)
- **Used by:** Menus and settings (4), Engine core (4), Game flow and input (3), World and play simulation (2), Platform layer (2), HUD and automap (1), Console (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/i_net.cc`, `.h` | 576 | Address handling; the socket startup is disabled |
| `cpp/src/n_bcast.cc`, `.h` | 209 | UDP broadcast link *(disabled with `#if 0`)* |
| `cpp/src/n_network.cc`, `.h` | 532 | Tic scheduling, ticcmd distribution, `N_TryRunTics` |
| `cpp/src/n_reliable.cc`, `.h` | 399 | TCP link *(disabled with `#if 0`)* |
| `cpp/src/unx_net.cc` | 94 | Linux socket helpers |
| `cpp/src/w32_net.cc` | 24 | Win32 socket helpers *(not compiled)* |

### Main data

`gametic`, `maketic` and the per-player command buffers `in_cmds[BACKUPTICS]` in `player_t`.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `net_node_c` | `cpp/src/n_reliable.h:24` | Remote computer | `sock`, `remote` |
| `net_address_c` | `cpp/src/i_net.h:57` | IP address and port | `addr[]`, `port` |

## 18. Renderer

OpenGL 1.x renderer, using fixed-function calls (`glBegin`, matrix stack, texture combiners). It also contains the image system.

36 files, 16,454 lines.

- **Uses:** EPI library (17), WAD and resources (14), Engine core (14), World and play simulation (12), Platform layer (9), DDF definitions (7), Game flow and input (4), Menus and settings (3), Console (2)
- **Used by:** Menus and settings (25), Console (22), Engine core (21), World and play simulation (16), WAD and resources (14), HUD and automap (11), Game flow and input (10), RTS scripts (6), Platform layer (4), Savegames (3), COAL bindings (2), Sound and music (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/r_bsp.h` | 41 | BSP globals |
| `cpp/src/r_camera.cc`, `.h` | 531 | Camera class *(not compiled)* |
| `cpp/src/r_colormap.cc`, `.h` | 1,227 | Colourmaps, light tables, palette effects |
| `cpp/src/r_doomtex.cc` | 626 | Builds images from patches, textures and flats |
| `cpp/src/r_draw.cc`, `.h` | 288 | 2D image drawing |
| `cpp/src/r_effects.cc`, `.h` | 357 | Full-screen effects (damage, powerups) |
| `cpp/src/r_gldefs.h` | 340 | Structures of the GL renderer |
| `cpp/src/r_image.cc`, `.h` | 1,867 | Image database: lookup, caching, animation |
| `cpp/src/r_local.h` | 53 | Internal interface of the renderer |
| `cpp/src/r_main.cc` | 350 | GL setup, driver workarounds, soft extensions |
| `cpp/src/r_md2.cc`, `.h` | 1,164 | MD2 model loading and drawing |
| `cpp/src/r_misc.cc`, `.h` | 522 | View setup, point/angle helpers |
| `cpp/src/r_modes.cc`, `.h` | 458 | Screen modes and resolution changes |
| `cpp/src/r_occlude.cc`, `.h` | 424 | Angle-range occlusion buffer |
| `cpp/src/r_render.cc` | 3,171 | BSP walk, walls, planes, mirrors, portals |
| `cpp/src/r_shader.cc`, `.h` | 884 | Dynamic light and glow shaders |
| `cpp/src/r_sky.cc`, `.h` | 1,027 | Sky boxes and sky geometry |
| `cpp/src/r_texgl.cc`, `.h` | 460 | Texture upload |
| `cpp/src/r_things.cc`, `.h` | 1,565 | Sprites, weapon sprites, crosshair, halos |
| `cpp/src/r_units.cc`, `.h` | 597 | Batches polygons and sends them to GL |
| `cpp/src/r_wipe.cc`, `.h` | 502 | Screen wipes |

### Main data

- Each frame, the BSP walk builds lists of `drawsub_c`, which contain `drawfloor_t`, `drawthing_t` and `drawmirror_c`; these are then drawn through the batches in `r_units.cc`.
- `image_c` is used well beyond the renderer: surfaces, HUD, menus and definitions all refer to images by pointer.
- `validcount` and `R_PointInSubsector` are defined here but used by the simulation.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `camera_c` | `cpp/src/r_camera.h:26` | Camera position and projection | `FOV`, `pos`, `dir`, `turn`, `mlook`, `horiz_slope`, `vert_slope`, `left_v`, `right_v`, `top_v`, `bottom_v`, `left_2D`, `right_2D`, `cone_cos`, `cone_tan` |
| `colormap_shader_c` : `abstract_shader_c` | `cpp/src/r_colormap.cc:749` | Implementation of `abstract_shader_c` | `colmap`, `light_lev`, `fade_tex`, `simple_cmap`, `lt_model`, `whites[]` |
| `post_t` | `cpp/src/r_doomtex.cc:67` | Column piece of a Doom picture | `topdelta`, `length` |
| `screen_fx_slot_c` | `cpp/src/r_effects.h:36` | Running screen effect | `def`, `active`, `power_link`, `time` |
| `drawthing_t` | `cpp/src/r_gldefs.h:126` | Sprite or model to draw | `next`, `prev`, `mo`, `is_model`, `mx`, `my`, `mz`, `top`, `bottom`, `y_clipping`, `image`, `flip`, `tx`, `tz`, `props`, `left_dx`, `left_dy`, `right_dx`, `right_dy`, `orig_top`, `orig_bottom`, `rd_l`, `rd_r`, `rd_prev`, `rd_next` |
| `drawfloor_t` | `cpp/src/r_gldefs.h:183` | Vertical region to draw | `is_lowest`, `is_highest`, `next_R`, `prev_R`, `f_h`, `c_h`, `top_h`, `floor`, `ceil`, `ef`, `props`, `things` |
| `drawmirror_c` | `cpp/src/r_gldefs.h:220` | Mirror or portal to draw | `seg`, `left`, `right`, `is_portal`, `drawsubs` |
| `drawseg_c` | `cpp/src/r_gldefs.h:247` | Wall to draw | `seg` |
| `drawsub_c` | `cpp/src/r_gldefs.h:254` | Subsector to draw | `sub`, `floors`, `floors_R`, `segs`, `mirrors`, `visible`, `sorted` |
| `cached_image_t` | `cpp/src/r_image.cc:96` | Image uploaded to GL | `parent`, `trans_map`, `hue`, `tex_id` |
| `image_c` | `cpp/src/r_image.h:62` | **One image** of any origin, with offsets, scale and animation | `actual_w`, `actual_h`, `total_w`, `total_h`, `offset_x`, `offset_y`, `scale_x`, `scale_y`, `opacity`, `name[]`, `source_type`, `source`, `source_palette`, `cache`, `anim` |
| `driver_bug_t` | `cpp/src/r_main.cc:55` | Workaround for a GL driver | `renderer`, `vendor`, `version`, `disable`, `enable` |
| `raw_md2_header_t` | `cpp/src/r_md2.cc:63` | MD2 file record | `ident[]`, `version`, `skin_width`, `skin_height`, `frame_size`, `num_skins`, `num_vertices`, `num_st`, `num_tris`, `num_glcmds`, `num_frames`, `ofs_skins`, `ofs_st`, `ofs_tris`, `ofs_frames`, `ofs_glcmds`, `ofs_end` |
| `raw_md2_texcoord_t` | `cpp/src/r_md2.cc:90` | MD2 file record | `s`, `t` |
| `raw_md2_triangle_t` | `cpp/src/r_md2.cc:96` | MD2 file record | `index_xyz[]`, `index_st[]` |
| `raw_md2_vertex_t` | `cpp/src/r_md2.cc:103` | MD2 file record | `x`, `y`, `z`, `light_normal` |
| `raw_md2_glcmd_t` | `cpp/src/r_md2.cc:110` | MD2 file record | `s`, `t`, `vert_index` |
| `raw_md2_frame_t` | `cpp/src/r_md2.cc:117` | MD2 file record | `scale[]`, `translate[]`, `name[]` |
| `raw_md2_skin_t` | `cpp/src/r_md2.cc:128` | MD2 file record | `name[]` |
| `md2_vertex_c` | `cpp/src/r_md2.cc:308` | Part of a loaded model | `x`, `y`, `z`, `normal_idx` |
| `md2_frame_c` | `cpp/src/r_md2.cc:315` | Part of a loaded model | `vertices`, `name`, `used_normals` |
| `md2_point_c` | `cpp/src/r_md2.cc:325` | Part of a loaded model | `skin_s`, `skin_t`, `vert_idx` |
| `md2_strip_c` | `cpp/src/r_md2.cc:333` | Part of a loaded model | `mode`, `count`, `first` |
| `md2_model_c` | `cpp/src/r_md2.cc:346` | Loaded model | `num_frames`, `num_points`, `num_strips`, `frames`, `points`, `strips`, `verts_per_frame` |
| `model_coord_data_t` | `cpp/src/r_md2.cc:618` | Parameters of a vertex callback | `mo`, `model`, `frame1`, `frame2`, `strip`, `lerp`, `x`, `y`, `z`, `is_weapon`, `is_fuzzy`, `xy_scale`, `z_scale`, `bias`, `im_right`, `im_top`, `fuzz_mul`, `fuzz_add`, `kx_mat`, `kz_mat`, `rx_mat`, `ry_mat`, `nm_colors[]`, `used_normals`, `is_additive` |
| `Compare_Res_pred` | `cpp/src/r_modes.cc:253` | Sort order | - |
| `scrmode_c` | `cpp/src/r_modes.h:41` | Screen mode | `width`, `height`, `depth`, `full` |
| `angle_range_t` | `cpp/src/r_occlude.cc:29` | Hidden range of angles | `low`, `high`, `next`, `prev` |
| `mirror_info_t` | `cpp/src/r_render.cc:162` | Active mirror transformation | `def`, `xc`, `xx`, `xy`, `yc`, `yx`, `yy`, `zc`, `z_scale`, `xy_scale`, `tc` |
| `wall_plane_data_t` | `cpp/src/r_render.cc:584` | Common wall and plane drawing data | `normal`, `div`, `light`, `col[]`, `trans`, `cmx`, `image`, `tx`, `tdx`, `ty`, `ty_mul`, `ty_skew`, `x_mat`, `y_mat`, `flood_emu`, `emu_mx`, `emu_my` |
| `wall_coord_data_t` | `cpp/src/r_render.cc:740` | Parameters of a vertex callback | `v_count`, `vert`, `tex_id`, `pass`, `blending`, `R`, `G`, `B`, `trans`, `div`, `tx0`, `ty0`, `tx_mul`, `ty_mul`, `normal`, `mid_masked` |
| `plane_coord_data_t` | `cpp/src/r_render.cc:796` | Parameters of a vertex callback | `v_count`, `vert`, `tex_id`, `pass`, `blending`, `R`, `G`, `B`, `trans`, `tx0`, `ty0`, `image_w`, `image_h`, `x_mat`, `y_mat`, `normal`, `slope` |
| `flood_emu_data_t` | `cpp/src/r_render.cc:1602` | Parameters of a vertex callback | `v_count`, `vert[]`, `tex_id`, `pass`, `R`, `G`, `B`, `plane_h`, `tx0`, `ty0`, `image_w`, `image_h`, `x_mat`, `y_mat`, `normal`, `piece_row`, `piece_col`, `h1`, `dh` |
| `light_image_c` | `cpp/src/r_shader.cc:43` | Light falloff texture and curve | `name`, `image`, `curve[]` |
| `dynlight_shader_c` : `abstract_shader_c` | `cpp/src/r_shader.cc:157` | Implementation of `abstract_shader_c` | `mo`, `lim[]` |
| `plane_glow_c` : `abstract_shader_c` | `cpp/src/r_shader.cc:401` | Implementation of `abstract_shader_c` | `mo`, `lim[]` |
| `wall_glow_c` : `abstract_shader_c` | `cpp/src/r_shader.cc:599` | Implementation of `abstract_shader_c` | `ld`, `mo`, `nx`, `ny` |
| `laser_glow_c` : `abstract_shader_c` | `cpp/src/r_shader.cc:655` | Implementation of `abstract_shader_c` | `s`, `e`, `length`, `normal`, `info`, `bright`, `lim[]` |
| `multi_color_c` | `cpp/src/r_shader.h:26` | Modulated and added colour | `mod_R`, `mod_G`, `mod_B`, `add_R`, `add_G`, `add_B` |
| `abstract_shader_c` | `cpp/src/r_shader.h:89` | Abstract light source | - |
| `sec_sky_ring_t` | `cpp/src/r_sky.cc:52` | Sectors sharing one sky height | `group`, `next`, `prev`, `max_h` |
| `fake_skybox_t` | `cpp/src/r_sky.cc:190` | Sky box made from a flat sky | `base_sky`, `fx_colmap`, `face_size`, `tex[]`, `face[]` |
| `psprite_coord_data_t` | `cpp/src/r_things.cc:96` | Parameters of a vertex callback | `vert[]`, `texc[]`, `lit_pos`, `col[]` |
| `thing_coord_data_t` | `cpp/src/r_things.cc:1145` | Parameters of a vertex callback | `mo`, `vert[]`, `texc[]`, `normal`, `col[]` |
| `local_gl_unit_t` | `cpp/src/r_units.cc:57` | Batched polygon and its GL state | `shape`, `env[]`, `tex[]`, `pass`, `blending`, `first`, `count` |
| `Compare_Unit_pred` | `cpp/src/r_units.cc:234` | Sort order | - |
| `local_gl_vert_t` | `cpp/src/r_units.h:32` | Batched vertex | `rgba[]`, `pos`, `texc[]`, `normal`, `edge` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `vcol_flags_e` | `cpp/src/r_colormap.h:73` | `VCOL_None`, `VCOL_Sky` |
| `y_clip_mode_e` | `cpp/src/r_gldefs.h:112` | `YCLIP_Never`, `YCLIP_Soft`, `YCLIP_Hard` |
| `image_opacity_e` | `cpp/src/r_image.h:51` | `OPAC_Unknown`, `OPAC_Solid`, `OPAC_Masked`, `OPAC_Complex` |
| `image_lookup_flags_e` | `cpp/src/r_image.h:173` | `ILF_Null`, `ILF_Exact`, `ILF_NoNew`, `ILF_Font` |
| `image_source_e` | `cpp/src/r_image.h:234` | `IMSRC_Graphic`, `IMSRC_Raw320x200`, `IMSRC_Sprite`, `IMSRC_Flat`, `IMSRC_Texture`, `IMSRC_User`, `IMSRC_TX_HI`, `IMSRC_Dummy` |
| `problematic_feature_e` | `cpp/src/r_main.cc:46` | `PFT_LIGHTING`, `PFT_COLOR_MAT`, `PFT_SKY`, `PFT_MULTI_TEX` |
| `increment_res_e` | `cpp/src/r_modes.h:80` | `RESINC_Size`, `RESINC_Depth`, `RESINC_Full` |
| `wall_tile_flag_e` | `cpp/src/r_render.cc:979` | `WTILF_IsExtra`, `WTILF_ExtraX`, `WTILF_ExtraY`, `WTILF_MidMask` |
| `sky_box_face_e` | `cpp/src/r_sky.h:38` | `WSKY_North`, `WSKY_East`, `WSKY_South`, `WSKY_West`, `WSKY_Top`, `WSKY_Bottom` |
| `upload_texture_flag_e` | `cpp/src/r_texgl.h:24` | `UPL_NONE`, `UPL_Smooth`, `UPL_Clamp`, `UPL_MipMap`, `UPL_Thresh` |
| `blending_mode_e` | `cpp/src/r_units.h:49` | `BL_NONE`, `BL_Masked`, `BL_Less`, `BL_Alpha`, `BL_Add`, `BL_CullBack`, `BL_CullFront`, `BL_NoZBuf`, `BL_ClampY` |
| `edge_environment_e` | `cpp/src/r_units.h:70` | `ENV_NONE`, `ENV_SKIP_RGB` |
| `wipetype_e` | `cpp/src/r_wipe.h:37` | `WIPE_None`, `WIPE_Melt`, `WIPE_Crossfade`, `WIPE_Pixelfade`, `WIPE_Top`, `WIPE_Bottom`, `WIPE_Left`, `WIPE_Right`, `WIPE_Spooky`, `WIPE_Doors`, `WIPE_NUMWIPES` |

## 19. HUD and automap

2D drawing, fonts, styles, messages and the automap.

10 files, 3,064 lines.

- **Uses:** Renderer (11), DDF definitions (8), Game flow and input (6), EPI library (5), Console (5), World and play simulation (4), Platform layer (4), Engine core (3), Networking (1), Menus and settings (1)
- **Used by:** COAL bindings (24), Menus and settings (23), Game flow and input (23), RTS scripts (13), Engine core (7), Console (5), World and play simulation (3)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/am_map.cc`, `.h` | 1,238 | Automap |
| `cpp/src/hu_draw.cc`, `.h` | 785 | 2D drawing used by the HUD, menus and console |
| `cpp/src/hu_font.cc`, `.h` | 509 | Fonts |
| `cpp/src/hu_stuff.cc`, `.h` | 293 | On-screen messages, HUD startup and drawing order |
| `cpp/src/hu_style.cc`, `.h` | 239 | Styles |

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `patchcache_t` | `cpp/src/hu_font.h:27` | Font characters from patches | `first`, `last`, `images`, `missing`, `width`, `height` |
| `image_subdiv_t` | `cpp/src/hu_font.h:45` | Font characters from one image | `total_w`, `total_h`, `sub_w`, `sub_h`, `images[]` |
| `font_c` | `cpp/src/hu_font.h:57` | Usable font | `def`, `p_cache`, `im_div` |
| `font_container_c` : `epi::array_c` | `cpp/src/hu_font.h:97` | List of `font_c` | - |
| `style_c` | `cpp/src/hu_style.h:26` | Usable style | `def`, `fonts[]`, `bg_image` |
| `style_container_c` : `epi::array_c` | `cpp/src/hu_style.h:47` | List of `style_c` | - |
| `mpoint_t` | `cpp/src/am_map.h:41` | Automap point and line | `x`, `y` |
| `mline_t` | `cpp/src/am_map.h:47` | Automap point and line | `a`, `b` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `automap_color_e` | `cpp/src/am_map.h:73` | `AMCOL_Grid`, `AMCOL_Allmap`, `AMCOL_Wall`, `AMCOL_Step`, `AMCOL_Ledge`, `AMCOL_Ceil`, `AMCOL_Secret`, `AMCOL_Player`, `AMCOL_Monster`, `AMCOL_Corpse`, `AMCOL_Item`, `AMCOL_Missile`, ... (14 in all) |
| `automap_state_e` | `cpp/src/am_map.h:99` | `AMST_Grid`, `AMST_Follow`, `AMST_Rotate`, `AMST_Things`, `AMST_Walls`, `AMST_Allmap` |

## 20. Sound and music

Sound effects with a software mixer, music players and the SDL audio device.

18 files, 5,293 lines.

- **Uses:** EPI library (20), Menus and settings (10), Timidity (7), Game flow and input (5), Platform layer (3), DDF definitions (3), Engine core (3), WAD and resources (2), World and play simulation (2), Renderer (1)
- **Used by:** Menus and settings (9), Engine core (9), Game flow and input (6), World and play simulation (5), Platform layer (5), RTS scripts (3), COAL bindings (1), Console (1)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/src/i_sound.cc` | 367 | Opens the SDL audio device |
| `cpp/src/s_blit.cc`, `.h` | 937 | Software mixer |
| `cpp/src/s_cache.cc`, `.h` | 277 | Sound effect cache; loads Doom, WAV and OGG sounds |
| `cpp/src/s_humid.cc`, `.h` | 558 | Humidity music player *(not compiled)* |
| `cpp/src/s_music.cc`, `.h` | 377 | Music selection and control |
| `cpp/src/s_ogg.cc`, `.h` | 704 | OGG Vorbis player |
| `cpp/src/s_sound.cc`, `.h` | 650 | Sound effects, channel choice |
| `cpp/src/s_timid.cc`, `.h` | 435 | Timidity player |
| `cpp/src/unx_music.cc` | 110 | Linux music startup |
| `cpp/src/w32_mus.cc` | 598 | Win32 MUS player *(not compiled)* |
| `cpp/src/w32_music.cc` | 280 | Win32 music startup *(not compiled)* |

### Main data

- `mix_chan[]` holds the playing sounds. The SDL audio thread reads it, so changes are made between `I_LockAudio` and `I_UnlockAudio`. This is the only component which uses a second thread.
- A playing sound refers to a `position_c`, which is part of a map object or sector.
- `music_player` is the current player.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `mix_channel_c` | `cpp/src/s_blit.h:51` | Playing sound | `state`, `data`, `category`, `def`, `pos`, `offset`, `length`, `delta`, `volume_L`, `volume_R`, `loop`, `boss` |
| `humdinger_c` | `cpp/src/s_humid.h:26` | Implementation of `abstract_music_c` | `hum_dev`, `cur_song`, `pcm_buf`, `buffers[]`, `format`, `looping`, `status` |
| `abstract_music_c` | `cpp/src/s_music.h:30` | Abstract music player | - |
| `datalump_s` | `cpp/src/s_ogg.cc:45` | OGG data in memory | `data`, `pos`, `size` |
| `oggplayer_c` : `abstract_music_c` | `cpp/src/s_ogg.cc:54` | Implementation of `abstract_music_c` | `status`, `looping`, `ogg_file`, `ogg_lump`, `ogg_stream`, `vorbis_inf`, `is_stereo`, `mono_buffer` |
| `tim_player_c` : `abstract_music_c` | `cpp/src/s_timid.cc:45` | Implementation of `abstract_music_c` | `status`, `looping`, `song` |
| `sound_mode_t` | `cpp/src/i_sound.cc:55` | Audio format to try | `freq`, `bits`, `stereo` |
| `musheader_t` | `cpp/src/w32_mus.cc:31` | MUS file header | `ID[]`, `scorelen`, `scorestart`, `channels`, `sec_channels`, `instrcnt`, `dummy` |
| `museventdesc_t` | `cpp/src/w32_mus.cc:44` | MUS event | `channel`, `event`, `last` |
| `w32_mus_player_c` : `abstract_music_c` | `cpp/src/w32_mus.cc:125` | Implementation of `abstract_music_c` | `data`, `length`, `song_info`, `pos`, `paused`, `looping`, `waitticks`, `chanVols[]` |

### Enumerations

| Type | Declared at | Values |
|---|---|---|
| `chan_state_e` | `cpp/src/s_blit.h:42` | `CHAN_Empty`, `CHAN_Playing`, `CHAN_Finished` |
| `status_e` | `cpp/src/s_humid.h:32` | `NOT_LOADED`, `PLAYING`, `PAUSED`, `STOPPED` |
| `status_e` | `cpp/src/s_ogg.cc:62` | `NOT_LOADED`, `PLAYING`, `PAUSED`, `STOPPED` |
| `sound_category_e` | `cpp/src/s_sound.h:54` | `SNCAT_UI`, `SNCAT_Player`, `SNCAT_Weapon`, `SNCAT_Opponent`, `SNCAT_Monster`, `SNCAT_Object`, `SNCAT_Level`, `SNCAT_NUMTYPES` |
| `fx_flag_e` | `cpp/src/s_sound.h:70` | `FX_NORMAL`, `FX_Boss`, `FX_Single`, `FX_Precious` |
| `status_e` | `cpp/src/s_timid.cc:48` | `NOT_LOADED`, `PLAYING`, `PAUSED`, `STOPPED` |
| `musevent_e` | `cpp/src/w32_mus.cc:53` | `MUS_EV_RELEASE_NOTE`, `MUS_EV_PLAY_NOTE`, `MUS_EV_PITCH_WHEEL`, `MUS_EV_SYSTEM`, `MUS_EV_CONTROLLER`, `MUS_EV_FIVE`, `MUS_EV_SCORE_END`, `MUS_EV_SEVEN` |
| `musctrl_e` | `cpp/src/w32_mus.cc:67` | `MUS_CTRL_INSTRUMENT`, `MUS_CTRL_BANK`, `MUS_CTRL_MODULATION`, `MUS_CTRL_VOLUME`, `MUS_CTRL_PAN`, `MUS_CTRL_EXPRESSION`, `MUS_CTRL_REVERB`, `MUS_CTRL_CHORUS`, `MUS_CTRL_SUSTAIN_PEDAL`, `MUS_CTRL_SOFT_PEDAL`, `MUS_CTRL_SOUNDS_OFF`, `MUS_CTRL_NOTES_OFF`, ... (16 in all) |

## 21. Timidity

MIDI synthesiser using GUS patches, found through `timidity.cfg`. An old version of TiMidity, adapted for EDGE. It is to be replaced by the Rust crate `rustysynth` (see [step 8](rust-migration.md#step-8-sound-and-music-replacing-timidity)).

18 files, 8,385 lines.

- **Uses:** Platform layer (2), Menus and settings (1)
- **Used by:** Sound and music (7)

### Files

| File | Lines | Contents |
|---|---:|---|
| `cpp/timidity/common.cc`, `.h` | 347 | File search path and opening |
| `cpp/timidity/config.h` | 133 | Compile-time settings |
| `cpp/timidity/ctrlmode.h` | 50 | Message output levels |
| `cpp/timidity/instrum.cc`, `.h` | 1,317 | Loads GUS patch instruments |
| `cpp/timidity/loadmidi.cc`, `.h` | 1,198 | Parses MIDI files into an event list |
| `cpp/timidity/mix.cc`, `.h` | 1,155 | Mixes voices, applies envelopes |
| `cpp/timidity/playmidi.cc`, `.h` | 1,859 | Plays MIDI events, manages voices and channels |
| `cpp/timidity/resample.cc`, `.h` | 834 | Resamples instruments, vibrato |
| `cpp/timidity/tables.cc`, `.h` | 1,023 | Frequency, volume and pan tables |
| `cpp/timidity/timidity.cc`, `.h` | 469 | Public interface, reads `timidity.cfg` |

### Main data

The current song, `voice[]`, `channel[]` and the tone banks are global.

### Structures and classes

| Type | Declared at | Purpose | Fields |
|---|---|---|---|
| `PathList` | `cpp/timidity/common.h:34` | Search directory | `path`, `next` |
| `Sample` | `cpp/timidity/instrum.h:25` | Instrument sample with its envelope | `loop_start`, `loop_end`, `data_length`, `sample_rate`, `low_freq`, `high_freq`, `root_freq`, `root_tune`, `fine_tune`, `envelope_rate[]`, `envelope_offset[]`, `modulation_rate[]`, `modulation_offset[]`, `volume`, `resonance`, `modEnvToFilterFc`, `modEnvToPitch`, `modLfoToFilterFc`, `data`, `tremolo_sweep_increment`, `tremolo_phase_increment`, `lfo_sweep_increment`, `lfo_phase_increment`, `vibrato_sweep_increment`, `vibrato_control_ratio`, `cutoff_freq`, `reverberation`, `chorusdepth`, `tremolo_depth`, `vibrato_depth`, `modes`, `attenuation`, `freq_center`, `panning`, `note_to_use`, `exclusiveClass`, `scale_tuning`, `keyToModEnvHold`, `keyToModEnvDecay`, `keyToVolEnvHold`, `keyToVolEnvDecay`, `freq_scale`, `vibrato_delay` |
| `Instrument` | `cpp/timidity/instrum.h:74` | Set of samples | `type`, `samples`, `sample`, `left_samples`, `left_sample`, `right_samples`, `right_sample`, `contents` |
| `InstrumentLayer` | `cpp/timidity/instrum.h:92` | Instrument for a velocity range | `lo`, `hi`, `size`, `instrument`, `next` |
| `ToneBankElement` | `cpp/timidity/instrum.h:109` | Instrument slot | `name`, `layer`, `layer_copy`, `font_type`, `sf_ix`, `last_used`, `tuning`, `note`, `amp`, `pan`, `strip_loop`, `strip_envelope`, `strip_tail` |
| `ToneBank` | `cpp/timidity/instrum.h:134` | 128 instrument slots | `name`, `tone[]` |
| `MidiEventList` | `cpp/timidity/loadmidi.h:25` | Event with link, while loading | `event`, `next` |
| `MidiSong` | `cpp/timidity/loadmidi.h:33` | Loaded song | `samples`, `events` |
| `MidiEvent` | `cpp/timidity/playmidi.h:25` | Timed event | `time`, `channel`, `type`, `a`, `b` |
| `Channel` | `cpp/timidity/playmidi.h:69` | MIDI channel state | `bank`, `program`, `volume`, `sustain`, `panning`, `pitchbend`, `expression`, `mono`, `variationbank`, `reverberation`, `chorusdepth`, `harmoniccontent`, `releasetime`, `attacktime`, `brightness`, `kit`, `sfx`, `pitchsens`, `pitchfactor`, `transpose`, `name` |
| `Voice` | `cpp/timidity/playmidi.h:109` | Sounding note | `status`, `channel`, `note`, `velocity`, `clone_type`, `sample`, `left_sample`, `right_sample`, `clone_voice`, `orig_frequency`, `frequency`, `sample_offset`, `loop_start`, `loop_end`, `envelope_volume`, `modulation_volume`, `envelope_target`, `modulation_target`, `tremolo_sweep`, `tremolo_sweep_position`, `tremolo_phase`, `lfo_sweep`, `lfo_sweep_position`, `lfo_phase`, `vibrato_sweep`, `vibrato_sweep_position`, `vibrato_depth`, `vibrato_delay`, `starttime`, `echo_delay_count`, `echo_delay`, `sample_increment`, `envelope_increment`, `modulation_increment`, `tremolo_phase_increment`, `lfo_phase_increment`, `left_mix`, `right_mix`, `lr_mix`, `rr_mix`, `ce_mix`, `lfe_mix`, `left_amp`, `right_amp`, `lr_amp`, `rr_amp`, `ce_amp`, `lfe_amp`, `volume`, `tremolo_volume`, `lfo_volume`, `vibrato_sample_increment[]`, `envelope_rate[]`, `envelope_offset[]`, `vibrato_phase`, `vibrato_control_ratio`, `vibrato_control_counter`, `envelope_stage`, `modulation_stage`, `control_counter`, `modulation_delay`, `modulation_counter`, `panning`, `panned` |
## 22. Third-party libraries, data and build

| Path | Contents |
|---|---|
| `cpp/lib_win32/` | Bundled GLEW 1.4, jpeg 6b, libogg 1.1.3, libpng 1.2.12, libvorbis 1.1.2 and zlib 1.2.3 for Windows. Not used by the Linux build |
| `cpp/lib_macosx/` | SDL startup code for macOS. Not used |
| `cpp/contrib/c_consol.c` | Old contributed console code. Not compiled |
| `cpp/Makefile.*`, `cpp/build/` | Old makefiles for other platforms, kept for their compiler settings |
| `build.rs`, `Cargo.toml` | Build C++ and Rust, create `edge.wad` and `edgeds.wad` |
| `data/mkewad.py` | Packs the DDF and RTS files and `coal_hud.ec` into `edgeds.wad`, and `coal_api.ec` into `edge.wad` |
| `data/doom/` | Standard DDF, RTS and COAL files |
| `docs/tech/` | Older design notes: savegames, demos, networking, coding style |

The Linux build links with the system versions of SDL 1.2 (sdl12-compat), OpenGL, GLEW, libpng, libjpeg, zlib, vorbisfile, vorbis and ogg.
