//! EDGE main program (E_Main),
//! game loop (E_Loop) and startup functions (was `e_main.cc`).
//!
//! -MH- 1998/07/02 "shootupdown" --> "true3dgameplay"
//! -MH- 1998/08/19 added up/down movement variables
//!
//! Based on the DOOM source code, Copyright (C) 1993-1996 id Software, Inc.
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

#![allow(non_snake_case)]

use std::cell::RefCell;
use std::ffi::{OsStr, c_int};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::ops::ControlFlow;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::time::{SystemTime, UNIX_EPOCH};

use edge_ddf::domain::DefKind;
use edge_demo::service::{DemoError, DemoService, DemoStatus};
use log::{debug, info, warn};

use crate::args::{self, Args};
use crate::bridge::*;
use crate::c_text::{atoi, show, to_c};
use crate::demo::{self, Playback};
use crate::demo_options::DemoOptions;
use crate::def_export::export_definitions;
use crate::directories::{Directories, FS_Access, InitDirectories};
use crate::game_files::{AddCommandLineFiles, filekind_e, find_main_wads};
use crate::logger;
use crate::path;
use crate::script_export::export_scripts;
use crate::settings::{FirstAction, turbo_scale};
use crate::w_ddf::W_ReadDDF;
use crate::w_rts::W_ReadRTS;
use crate::w_wad::{W_AddRawFilename, W_InitMultipleFiles, definition_sources, script_sources};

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

    let Started { args, files, playback } = E_Startup(args);
    let demo = match playback {
        Some(playback) => Some(playback.start(files)),
        None => {
            let seed = I_PureRandom();
            E_InitialState(&args, seed);
            recorder(&args, files, seed)
        }
    };
    let mut recorders = Recorders {
        state: StateRecorder::from_args(&args),
        demo,
    };
    bridge_startup_complete();
    debug!("- Entering game loop...");

    while !bridge_quit_requested() {
        // We always do this once here, although the engine may
        // makes in own calls to keep on top of the event processing
        bridge_read_input();

        if bridge_is_active() && E_Tick(&mut recorders).is_break() {
            break;
        }
    }
    // As when quitting from the menu.  The C++ code left this out, so the
    // sound thread could crash while the program ended.
    bridge_stop_music();
    bridge_system_shutdown();
    bridge_shutdown(); // Shutdown whatever at this point
}

fn or_fatal<T>(result: Result<T, String>) -> T {
    result.unwrap_or_else(|message| I_Error(&message))
}

fn environment(name: &str) -> Option<Vec<u8>> {
    std::env::var_os(name).map(OsStringExt::into_vec)
}

/// The demo which the command line asks to record.  The game must have
/// accepted the level: a mistake should not replace an older demo.
fn recorder(args: &Args, files: Vec<String>, seed: c_int) -> Option<Box<dyn DemoService>> {
    match or_fatal(DemoOptions::from_args(args)) {
        Some(DemoOptions::Record { file, format }) => {
            Some(or_fatal(demo::recorder(&file, format, files, seed)))
        }
        _ => None,
    }
}

/// What is known after the startup.
struct Started {
    /// May have been extended by a "parms" file.
    args: Args,
    /// Names of the data files.
    files: Vec<String>,
    /// The demo to play.
    playback: Option<Playback>,
}

fn E_Startup(mut args: Args) -> Started {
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
    // also reports mistakes before loading everything
    let playback = match or_fatal(DemoOptions::from_args(&args)) {
        Some(DemoOptions::Play { file }) => Some(or_fatal(Playback::read(&file))),
        _ => None,
    };
    if let Some(playback) = &playback {
        settings.nosound = !playback.sound;
    }
    set_settings(&settings);

    bridge_system_startup();
    bridge_global_progress(0, 0, 1);

    let files = RefCell::new(Vec::new());
    let add_file = |name: &[u8], kind| {
        W_AddRawFilename(name, kind);
        files.borrow_mut().push(demo::file_name(name));
    };
    let add_command_line_files = || {
        for file in or_fatal(AddCommandLineFiles(&args, &dirs.game_dir)) {
            add_file(&file.filename, file.kind);
        }
    };

    // The number is a rough indication of progress time.
    let startcode: &[(c_int, &dyn Fn())] = &[
        (1, &|| bridge_ddf_init()),
        (1, &|| IdentifyVersion(&args, &dirs.game_dir, &add_file)),
        (1, &add_command_line_files),
        (1, &|| CheckTurbo(&args)),
        (1, &|| bridge_rad_init()),
        (4, &|| W_InitMultipleFiles(&dirs.cache_dir)),
        (1, &|| bridge_v_init_palette()),
        (2, &|| bridge_hu_init()),
        (3, &|| bridge_w_init_flats()),
        (10, &|| bridge_w_init_textures()),
        (1, &|| bridge_con_start()),
        (1, &|| bridge_verify_edge_wad()),
        (1, &|| bridge_m_init_con_vars()),
        (21, &|| read_definitions(&args, &dirs)),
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
    Started { args, files: files.take(), playback }
}

/// Adds an IWAD and EDGE.WAD. -ES-  2000/01/01 Rewritten.
fn IdentifyVersion(args: &Args, game_dir: &[u8], add_file: &dyn Fn(&[u8], filekind_e)) {
    debug!("- Identify Version");
    let wads = or_fatal(find_main_wads(
        args,
        game_dir,
        environment("DOOMWADDIR").as_deref(),
    ));
    add_file(&wads.iwad, filekind_e::FLKIND_IWad);

    let base = path::PATH_GetBasename(&wads.iwad);
    set_iwad_base(&to_c(base));
    debug!("IWAD BASE = [{}]", show(base));

    add_file(&wads.edge_wad, filekind_e::FLKIND_EWad);
    match &wads.definitions_wad {
        Some(file) => add_file(file, filekind_e::FLKIND_DWad),
        None => info!("No edgeds.wad found: the DDF files must come from elsewhere"),
    }
}

/// Reads DDF and RTS, and gives the definitions and scripts to the rest of the engine.
/// Scripts name definitions, so DDF is first.
fn read_definitions(args: &Args, dirs: &Directories) {
    let external = args.M_GetParm("-ddf").map(|_| dirs.ddf_dir.as_slice());
    let sources = definition_sources(external);
    let progress = |number| bridge_local_progress(number as c_int, DefKind::ALL.len() as c_int);
    let definitions = W_ReadDDF(&sources, ddf_strictness(), ddf_is_lax(), progress);
    let definitions = definitions.unwrap_or_else(|error| I_Error(&format!("{error}\n")));
    let exporter = export_definitions(&definitions);

    let sources = script_sources(external);
    let maps = W_ReadRTS(sources, &definitions, ddf_strictness());
    let maps = maps.unwrap_or_else(|error| I_Error(&format!("{error}\n")));
    export_scripts(&maps, exporter);
}

fn CheckTurbo(args: &Args) {
    let scale = turbo_scale(args);
    if let Some(scale) = scale {
        bridge_turbo_message(scale);
    }
    bridge_set_turbo(scale.unwrap_or(100));
}

fn E_InitialState(args: &Args, seed: c_int) {
    debug!("- Setting up Initial State...");
    match FirstAction::from_args(args) {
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
        } => new_game(skill, deathmatch, &map, bots, seed),
    }
}

/// This Function is called for a single loop in the system: it draws a frame,
/// then advances the game by however many tics are due.
///
/// -ACB- 1999/09/24 Written
/// -ACB- 2004/05/31 Namespace'd
fn E_Tick(recorders: &mut Recorders) -> ControlFlow<()> {
    // -ES- 1998/09/11 It's a good idea to frequently check the heap
    // (Z_CheckHeap, which was already commented out in the C++ code)

    // the player may have started another game
    recorders.update_demo()?;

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
            recorders.begin_tic();
            bridge_g_ticker();
            recorders.end_tic();
        }
        bridge_sound_ticker();
        bridge_music_ticker(); // -ACB- 1999/11/13 Improved music update routines

        bridge_net_update(); // check for new console commands

        if let Some(recorder) = &mut recorders.state {
            recorder.record()?;
        }
        if recorders.update_demo()? == DemoStatus::ActionPending {
            break; // the remaining tics follow after the next picture
        }
    }
    ControlFlow::Continue(())
}

/// What the command line asks to record or to play.
struct Recorders {
    state: Option<StateRecorder>,
    demo: Option<Box<dyn DemoService>>,
}

impl Recorders {
    fn begin_tic(&mut self) {
        if let Some(demo) = &mut self.demo {
            demo.begin_tic();
        }
    }

    fn end_tic(&mut self) {
        if let Some(demo) = &mut self.demo {
            demo.end_tic().unwrap_or_else(demo_error);
        }
    }

    /// The game ends together with the demo.
    fn update_demo(&mut self) -> ControlFlow<(), DemoStatus> {
        let Some(demo) = &mut self.demo else {
            return ControlFlow::Continue(DemoStatus::Active);
        };
        match demo.update().unwrap_or_else(demo_error) {
            DemoStatus::Complete => {
                info!("The demo is complete.");
                ControlFlow::Break(())
            }
            DemoStatus::Abandoned => {
                warn!("The demo ends before the exit of the level.");
                ControlFlow::Break(())
            }
            status => ControlFlow::Continue(status),
        }
    }
}

fn demo_error<T>(error: DemoError) -> T {
    I_Error(&format!("{error}\n"))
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

    fn record(&mut self) -> ControlFlow<()> {
        // 0 means that no level is being played
        let hash = bridge_state_hash();
        if hash != 0 {
            let result = writeln!(self.file, "{hash:016x}").and_then(|()| self.file.flush());
            if let Err(e) = result {
                I_Error(&format!("Unable to record the game state: {e}\n"));
            }
            self.remaining -= 1;
            if self.remaining <= 0 {
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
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
