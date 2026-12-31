//! EDGE main program (E_Main),
//! game loop (E_Loop) and startup functions (was `e_main.cc`).
//!
//! -MH- 1998/07/02 "shootupdown" --> "true3dgameplay"
//! -MH- 1998/08/19 added up/down movement variables
//!
//! Based on the DOOM source code, Copyright (C) 1993-1996 id Software, Inc.
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

#![allow(non_snake_case)]

use std::ffi::{OsStr, c_int};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::time::{SystemTime, UNIX_EPOCH};

use log::{debug, info};

use crate::args::{self, Args};
use crate::bridge::*;
use crate::c_text::{atoi, show, to_c};
use crate::directories::{FS_Access, InitDirectories};
use crate::game_files::{AddCommandLineFiles, filekind_e, find_main_wads};
use crate::logger;
use crate::path;
use crate::settings::{FirstAction, turbo_scale};

/// Runs the game until the player quits.
///
/// -ACB- 1998/08/10 Removed all reference to a gamemap, episode and mission
///                  Used LanguageLookup() for lang specifics.
///
/// -ACB- 1998/09/06 Removed all the unused code that no longer has
///                  relevance.
///
/// -ACB- 1999/09/04 Removed statcopy parm check - UNUSED
///
/// -ACB- 2004/05/31 Moved into a namespace, the c++ revolution begins....
pub fn E_Main(program_args: Vec<Vec<u8>>) {
    // FIXME: setup argument handler NOW
    bridge_early_init(program_args.iter().skip(1).any(|arg| arg == b"-core"));

    // Implemented here - since we need to bring the memory manager up first
    // -ACB- 2004/05/31
    let defaults = Some(&b"edge.cmd"[..]).filter(|file| FS_Access(file));
    let args = or_fatal(Args::M_InitArguments(&program_args, defaults));
    args::set_global(args.clone());

    let args = E_Startup(args);
    E_InitialState(&args);
    bridge_startup_complete();
    debug!("- Entering game loop...");

    let mut recorder = StateRecorder::from_args(&args);
    while !bridge_quit_requested() {
        // We always do this once here, although the engine may
        // makes in own calls to keep on top of the event processing
        bridge_read_input();

        if bridge_is_active() && E_Tick(&mut recorder).is_break() {
            break;
        }
    }
    bridge_shutdown(); // Shutdown whatever at this point
}

fn or_fatal<T>(result: Result<T, String>) -> T {
    result.unwrap_or_else(|message| I_Error(&message))
}

fn environment(name: &str) -> Option<Vec<u8>> {
    std::env::var_os(name).map(OsStringExt::into_vec)
}

/// Returns the arguments, which may have been extended by a "parms" file.
fn E_Startup(mut args: Args) -> Args {
    // Version check ?
    if args.has("-version") {
        bridge_show_version_and_exit();
    }

    let dirs = or_fatal(InitDirectories(&mut args, environment("HOME").as_deref()));
    args::set_global(args.clone());
    set_directories(&dirs);
    bridge_open_log_files(!args.has("-nolog"));

    bridge_console_init();
    logger::install();
    bridge_show_banner();
    info!("Command-line Options:");
    for line in args.M_DebugDumpArgs() {
        info!("{line}");
    }

    bridge_load_config();
    bridge_console_args();
    let mut settings = settings();
    settings.SetGlobalVars(&args);
    set_settings(&settings);

    bridge_system_startup();
    bridge_global_progress(0, 0, 1);

    let add_command_line_files = || {
        for file in or_fatal(AddCommandLineFiles(&args, &dirs.game_dir)) {
            W_AddRawFilename(&file.filename, file.kind);
        }
    };

    // The number is a rough indication of progress time.
    let startcode: &[(c_int, &dyn Fn())] = &[
        (1, &|| bridge_ddf_init()),
        (1, &|| IdentifyVersion(&args, &dirs.game_dir)),
        (1, &add_command_line_files),
        (1, &|| CheckTurbo(&args)),
        (1, &|| bridge_rad_init()),
        (4, &|| bridge_w_init_files()),
        (1, &|| bridge_v_init_palette()),
        (2, &|| bridge_hu_init()),
        (3, &|| bridge_w_init_flats()),
        (10, &|| bridge_w_init_textures()),
        (1, &|| bridge_con_start()),
        (1, &|| bridge_verify_edge_wad()),
        (1, &|| bridge_m_init_con_vars()),
        (20, &|| bridge_w_read_ddf()),
        (1, &|| bridge_ddf_clean_up()),
        (1, &|| bridge_set_language()),
        (1, &|| bridge_show_notice()),
        (1, &|| bridge_sv_init()),
        (10, &|| bridge_w_create_user_images()),
        (20, &|| bridge_w_init_sprites()),
        (3, &|| bridge_w_process_tx_hi()),
        (1, &|| bridge_w_init_models()),
        (1, &|| bridge_m_init()),
        (3, &|| bridge_r_init()),
        (1, &|| bridge_p_init()),
        (1, &|| bridge_p_map_init()),
        (1, &|| bridge_p_init_switches()),
        (1, &|| bridge_w_init_anims()),
        (1, &|| bridge_s_init()),
        (1, &|| bridge_n_init()),
        (1, &|| bridge_m_cheat_init()),
        (1, &|| bridge_vm_init()),
        (8, &|| bridge_vm_load_scripts()),
    ];
    let total = startcode.iter().map(|(share, _)| share).sum();
    let mut done = 0;
    // Cycle through all the startup functions
    for (share, step) in startcode {
        bridge_global_progress(done, *share, total);
        step();
        done += share;
    }
    bridge_global_progress(100, 0, 100);
    args
}

/// Adds an IWAD and EDGE.WAD. -ES-  2000/01/01 Rewritten.
fn IdentifyVersion(args: &Args, game_dir: &[u8]) {
    debug!("- Identify Version");
    let wads = or_fatal(find_main_wads(
        args,
        game_dir,
        environment("DOOMWADDIR").as_deref(),
    ));
    W_AddRawFilename(&wads.iwad, filekind_e::FLKIND_IWad);

    let base = path::PATH_GetBasename(&wads.iwad);
    set_iwad_base(&to_c(base));
    debug!("IWAD BASE = [{}]", show(base));

    W_AddRawFilename(&wads.edge_wad, filekind_e::FLKIND_EWad);
    match &wads.definitions_wad {
        Some(file) => W_AddRawFilename(file, filekind_e::FLKIND_DWad),
        None => info!("No edgeds.wad found: the DDF files must come from elsewhere"),
    }
}

fn CheckTurbo(args: &Args) {
    let scale = turbo_scale(args);
    if let Some(scale) = scale {
        bridge_turbo_message(scale);
    }
    bridge_set_turbo(scale.unwrap_or(100));
}

fn E_InitialState(args: &Args) {
    debug!("- Setting up Initial State...");
    match or_fatal(FirstAction::from_args(args)) {
        FirstAction::LoadGame(slot) => bridge_load_game(slot),
        FirstAction::ShowTitle => {
            debug!("- Startup: showing title screen.");
            bridge_start_title();
        }
        FirstAction::NewGame {
            skill,
            deathmatch,
            map,
            bots,
        } => new_game(skill, deathmatch, &map, bots),
    }
}

/// This Function is called for a single loop in the system: it draws a frame,
/// then advances the game by however many tics are due.
///
/// -ACB- 1999/09/24 Written
/// -ACB- 2004/05/31 Namespace'd
fn E_Tick(recorder: &mut Option<StateRecorder>) -> std::ops::ControlFlow<()> {
    // -ES- 1998/09/11 It's a good idea to frequently check the heap
    // (Z_CheckHeap, which was already commented out in the C++ code)

    bridge_big_stuff();

    // Update display, next frame, with current state.
    bridge_display();

    // this also runs the responder chain via E_ProcessEvents
    let (count, fresh) = N_TryRunTics();
    if count <= 0 {
        I_Error("No tics to run\n");
    }
    // run the tics
    for _ in 0..count {
        bridge_con_ticker();
        bridge_m_ticker();
        if fresh {
            bridge_g_ticker();
        }
        bridge_sound_ticker();
        bridge_music_ticker(); // -ACB- 1999/11/13 Improved music update routines

        bridge_net_update(); // check for new console commands

        if let Some(recorder) = recorder {
            recorder.record()?;
        }
    }
    std::ops::ControlFlow::Continue(())
}

/// Writes a checksum of the game state for every tic, then quits.  Used by
/// tests/gameplay.rs.  The options are `-record-state <file>` and
/// `-record-tics <count>`.
struct StateRecorder {
    file: BufWriter<File>,
    remaining: c_int,
}

impl StateRecorder {
    fn from_args(args: &Args) -> Option<Self> {
        let name = args.M_GetParm("-record-state")?;
        let file = File::create(OsStr::from_bytes(name.to_bytes()))
            .unwrap_or_else(|e| I_Error(&format!("Unable to create {}: {e}\n", show(name.to_bytes()))));
        Some(Self {
            file: BufWriter::new(file),
            remaining: args.M_GetParm("-record-tics").map_or(35, |v| atoi(v.to_bytes())),
        })
    }

    fn record(&mut self) -> std::ops::ControlFlow<()> {
        // 0 means that no level is being played
        let hash = bridge_state_hash();
        if hash != 0 {
            let result = writeln!(self.file, "{hash:016x}").and_then(|()| self.file.flush());
            if let Err(e) = result {
                I_Error(&format!("Unable to record the game state: {e}\n"));
            }
            self.remaining -= 1;
            if self.remaining <= 0 {
                return std::ops::ControlFlow::Break(());
            }
        }
        std::ops::ControlFlow::Continue(())
    }
}

// ---- Interface for the C++ code ----

/// Called when the player quits from the menu (declared in e_main.h).
#[unsafe(no_mangle)]
pub extern "C" fn E_EngineShutdown() {
    bridge_quit_net_game();
    bridge_stop_music();

    // Pause to allow sounds to finish
    for _ in 0..30 {
        bridge_sound_ticker();
        bridge_sleep(50);
    }
    bridge_sound_shutdown();
}

/// Returns as-random-as-possible 32 bit values, for seeding the random numbers
/// (declared in i_system.h).  The `-seed` option fixes it, which makes the
/// whole game repeatable.
#[unsafe(no_mangle)]
pub extern "C" fn I_PureRandom() -> c_int {
    if let Some(seed) = args::global_value("-seed") {
        return atoi(seed.to_bytes());
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    ((now.as_secs() as u32 ^ now.as_micros() as u32) & 0x7fff_ffff) as c_int
}
