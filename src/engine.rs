//! Startup and the main loop (was `E_Main` in `e_main.cc`).
//!
//! Based on the DOOM source code, Copyright (C) 1993-1996 id Software, Inc.
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

use std::ffi::{OsStr, c_int};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::args::{self, Args};
use crate::bridge::*;
use crate::c_text::{atoi, show, to_c};
use crate::directories::{Directories, is_readable};
use crate::game_files::{FileKind, command_line_files, find_main_wads};
use crate::path;
use crate::settings::{FirstAction, turbo_scale};

/// Runs the game until the player quits.
pub fn run(program_args: Vec<Vec<u8>>) {
    bridge_early_init(program_args.iter().skip(1).any(|arg| arg == b"-core"));

    let defaults = Some(&b"edge.cmd"[..]).filter(|file| is_readable(file));
    let args = or_fatal(Args::new(&program_args, defaults));
    args::set_global(args.clone());

    let args = startup(args);
    start_first_game(&args);
    bridge_startup_complete();
    debug("- Entering game loop...\n");

    let mut recorder = StateRecorder::from_args(&args);
    while !bridge_quit_requested() {
        // the engine may also do this itself, to keep up with events
        bridge_read_input();

        if bridge_is_active() && tick(&mut recorder).is_break() {
            break;
        }
    }
    bridge_shutdown();
}

fn or_fatal<T>(result: Result<T, String>) -> T {
    result.unwrap_or_else(|message| fatal(&message))
}

fn environment(name: &str) -> Option<Vec<u8>> {
    std::env::var_os(name).map(OsStringExt::into_vec)
}

/// Returns the arguments, which may have been extended by a "parms" file.
fn startup(mut args: Args) -> Args {
    if args.has("-version") {
        bridge_show_version_and_exit();
    }

    let dirs = or_fatal(Directories::find(&mut args, environment("HOME").as_deref()));
    args::set_global(args.clone());
    set_directories(&dirs);
    bridge_open_log_files(!args.has("-nolog"));

    bridge_console_init();
    bridge_show_banner();
    print("Command-line Options:\n");
    args.describe().iter().for_each(|line| print(line));

    bridge_load_config();
    bridge_console_args();
    let mut settings = settings();
    settings.apply(&args);
    set_settings(&settings);

    bridge_system_startup();
    bridge_global_progress(0, 0, 1);

    let add_main_wads = || add_main_wads(&args, &dirs.game);
    let add_extra_files = || {
        for file in or_fatal(command_line_files(&args, &dirs.game)) {
            add_file(&file.name, file.kind);
        }
    };
    let set_turbo = || {
        let scale = turbo_scale(&args);
        if let Some(scale) = scale {
            bridge_turbo_message(scale);
        }
        bridge_set_turbo(scale.unwrap_or(100));
    };

    // Each step has a rough share of the progress bar.
    let steps: &[(c_int, &dyn Fn())] = &[
        (1, &|| bridge_ddf_init()),
        (1, &add_main_wads),
        (1, &add_extra_files),
        (1, &set_turbo),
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
    let total = steps.iter().map(|(share, _)| share).sum();
    let mut done = 0;
    for (share, step) in steps {
        bridge_global_progress(done, *share, total);
        step();
        done += share;
    }
    bridge_global_progress(100, 0, 100);
    args
}

fn add_main_wads(args: &Args, game_dir: &[u8]) {
    debug("- Identify Version\n");
    let wads = or_fatal(find_main_wads(
        args,
        game_dir,
        environment("DOOMWADDIR").as_deref(),
    ));
    add_file(&wads.iwad, FileKind::IWad);

    let base = path::basename(&wads.iwad);
    set_iwad_base(&to_c(base));
    debug(&format!("IWAD BASE = [{}]\n", show(base)));

    add_file(&wads.edge_wad, FileKind::EWad);
    match &wads.definitions_wad {
        Some(file) => add_file(file, FileKind::DWad),
        None => print("No edgeds.wad found: the DDF files must come from elsewhere\n"),
    }
}

fn start_first_game(args: &Args) {
    debug("- Setting up Initial State...\n");
    match or_fatal(FirstAction::from_args(args)) {
        FirstAction::LoadGame(slot) => bridge_load_game(slot),
        FirstAction::ShowTitle => {
            debug("- Startup: showing title screen.\n");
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

/// One pass of the main loop: draws a frame, then advances the game by
/// however many tics are due.
fn tick(recorder: &mut Option<StateRecorder>) -> std::ops::ControlFlow<()> {
    bridge_big_stuff();
    bridge_display();

    // this also passes input events to the menu, game, etc
    let (count, fresh) = try_run_tics();
    if count <= 0 {
        fatal("No tics to run\n");
    }
    for _ in 0..count {
        bridge_con_ticker();
        bridge_m_ticker();
        if fresh {
            bridge_g_ticker();
        }
        bridge_sound_ticker();
        bridge_music_ticker();
        // check for new console commands
        bridge_net_update();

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
        let name = args.value("-record-state")?;
        let file = File::create(OsStr::from_bytes(name.to_bytes()))
            .unwrap_or_else(|e| fatal(&format!("Unable to create {}: {e}\n", show(name.to_bytes()))));
        Some(Self {
            file: BufWriter::new(file),
            remaining: args.value("-record-tics").map_or(35, |v| atoi(v.to_bytes())),
        })
    }

    fn record(&mut self) -> std::ops::ControlFlow<()> {
        // 0 means that no level is being played
        let hash = bridge_state_hash();
        if hash != 0 {
            let result = writeln!(self.file, "{hash:016x}").and_then(|()| self.file.flush());
            if let Err(e) = result {
                fatal(&format!("Unable to record the game state: {e}\n"));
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

    // let the last sounds finish
    for _ in 0..30 {
        bridge_sound_ticker();
        bridge_sleep(50);
    }
    bridge_sound_shutdown();
}

/// A number which differs each time, for seeding the random numbers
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
