//! The C++ functions which the Rust code calls (cpp/src/e_bridge.cc).
//!
//! Those functions stop any C++ exception from reaching Rust, and none of
//! them keeps a pointer it is given.

#![allow(non_camel_case_types, non_snake_case)]

use std::ffi::{CStr, c_char, c_int};

use edge_parse::domain::Strictness;

use crate::c_text::to_c;
use crate::directories::Directories;
use crate::settings::{bridge_settings_t, gameflags_t};

/// Same value as in cpp/src/e_player.h.
const MAXPLAYERS: usize = 16;

/// What a player does in the next tic.  Same layout as in
/// cpp/src/e_bridge.cc.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct bridge_command_t {
    pub player: c_int,
    pub is_bot: bool,
    pub angleturn: i16,
    pub mlookturn: i16,
    pub forwardmove: i8,
    pub sidemove: i8,
    pub upwardmove: i8,
    pub buttons: u8,
    pub extbuttons: u8,
}

/// The options of the current level.  Same layout as in
/// cpp/src/e_bridge.cc.
#[repr(C)]
#[derive(Debug, Clone, Default)]
pub struct bridge_level_t {
    pub flags: gameflags_t,
    /// 0 is the easiest.
    pub skill: c_int,
    pub deathmatch: c_int,
    /// Values of the console variables with these names.
    pub aggression: c_int,
    pub goobers: c_int,
}

// The C++ side checks the same sizes.
const _: () = assert!(size_of::<bridge_command_t>() == 16 && size_of::<bridge_level_t>() == 48);

unsafe extern "C" {
    unsafe fn bridge_error(message: *const c_char) -> !;
    unsafe fn bridge_print(message: *const c_char);
    unsafe fn bridge_debug(message: *const c_char);
    unsafe fn bridge_set_directories(
        home: *const c_char,
        game: *const c_char,
        ddf: *const c_char,
        cache: *const c_char,
        save: *const c_char,
        screenshot: *const c_char,
        config: *const c_char,
    );
    unsafe fn bridge_get_settings(settings: *mut bridge_settings_t);
    unsafe fn bridge_set_settings(settings: *const bridge_settings_t);
    unsafe fn bridge_set_iwad_base(name: *const c_char);
    unsafe fn bridge_new_game(
        skill: c_int,
        deathmatch: c_int,
        map: *const c_char,
        bots: c_int,
        random_seed: c_int,
        level: *const bridge_level_t,
    );
    unsafe fn bridge_level_name() -> *const c_char;
    unsafe fn bridge_get_level(level: *mut bridge_level_t);
    unsafe fn bridge_set_next_command(command: *const bridge_command_t);
    unsafe fn bridge_get_next_commands(commands: *mut bridge_command_t) -> c_int;
    unsafe fn bridge_try_run_tics(fresh: *mut bool) -> c_int;
    unsafe fn bridge_node_message(message: *const c_char);

    // startup and shutdown
    pub safe fn bridge_early_init(allow_core_dump: bool);
    pub safe fn bridge_show_version_and_exit() -> !;
    pub safe fn bridge_open_log_files(want_log: bool);
    pub safe fn bridge_console_init();
    pub safe fn bridge_show_banner();
    pub safe fn bridge_load_config();
    pub safe fn bridge_console_args();
    pub safe fn bridge_system_startup();
    pub safe fn bridge_startup_complete();
    pub safe fn bridge_shutdown();
    pub safe fn bridge_node_progress(percent: c_int);
    pub safe fn bridge_show_disk_icon();
    pub safe fn bridge_local_progress(step: c_int, total: c_int);
    pub safe fn bridge_global_progress(step: c_int, size: c_int, total: c_int);
    pub safe fn bridge_turbo_message(scale: c_int);
    pub safe fn bridge_set_turbo(scale: c_int);

    // startup steps, in the order they are used
    pub safe fn bridge_ddf_init();
    pub safe fn bridge_rad_init();
    pub safe fn bridge_v_init_palette();
    pub safe fn bridge_hu_init();
    pub safe fn bridge_w_init_flats();
    pub safe fn bridge_w_init_textures();
    pub safe fn bridge_con_start();
    pub safe fn bridge_verify_edge_wad();
    pub safe fn bridge_m_init_con_vars();
    pub safe fn bridge_set_language();
    pub safe fn bridge_show_notice();
    pub safe fn bridge_sv_init();
    pub safe fn bridge_w_create_user_images();
    pub safe fn bridge_w_init_sprites();
    pub safe fn bridge_w_process_tx_hi();
    pub safe fn bridge_w_init_models();
    pub safe fn bridge_m_init();
    pub safe fn bridge_r_init();
    pub safe fn bridge_p_init();
    pub safe fn bridge_p_map_init();
    pub safe fn bridge_p_init_switches();
    pub safe fn bridge_w_init_anims();
    pub safe fn bridge_s_init();
    pub safe fn bridge_n_init();
    pub safe fn bridge_m_cheat_init();
    pub safe fn bridge_vm_init();
    pub safe fn bridge_vm_load_scripts();

    // starting a game
    pub safe fn bridge_start_title();
    pub safe fn bridge_load_game(slot: c_int);

    // main loop
    pub safe fn bridge_read_input();
    pub safe fn bridge_is_active() -> bool;
    pub safe fn bridge_quit_requested() -> bool;
    pub safe fn bridge_big_stuff();
    pub safe fn bridge_display();
    pub safe fn bridge_con_ticker();
    pub safe fn bridge_m_ticker();
    pub safe fn bridge_g_ticker();
    pub safe fn bridge_sound_ticker();
    pub safe fn bridge_music_ticker();
    pub safe fn bridge_net_update();
    pub safe fn bridge_state_hash() -> u64;

    // recording and playing demos
    pub safe fn bridge_level_time() -> c_int;
    pub safe fn bridge_pending_action() -> c_int;

    // used when quitting
    pub safe fn bridge_quit_net_game();
    pub safe fn bridge_stop_music();
    pub safe fn bridge_sound_shutdown();
    pub safe fn bridge_system_shutdown();
    pub safe fn bridge_sleep(milliseconds: c_int);
}

unsafe extern "C" {
    // from `cpp/ddf/main.cc`, set by `bridge_set_settings`
    static strict_errors: bool;
    static lax_errors: bool;
    static no_warnings: bool;
}

// SAFETY, for all functions below: every pointer which is passed is valid
// for the whole call.

/// Shows an error message and ends the program.
pub fn I_Error(message: &str) -> ! {
    let message = to_c(message.as_bytes());
    unsafe { bridge_error(message.as_ptr()) }
}

/// Prints to the console and the log file.  Only for the logger: other code
/// uses the `log` macros.
pub fn I_Printf(message: &str) {
    let message = to_c(message.as_bytes());
    unsafe { bridge_print(message.as_ptr()) }
}

/// Prints to the debug file.  Only for the logger, too.
pub fn I_Debugf(message: &str) {
    let message = to_c(message.as_bytes());
    unsafe { bridge_debug(message.as_ptr()) }
}

/// Shows on the startup screen what the node builder does.
pub fn E_NodeMessage(message: &str) {
    let message = to_c(message.as_bytes());
    unsafe { bridge_node_message(message.as_ptr()) }
}

pub fn set_directories(dirs: &Directories) {
    let home = to_c(&dirs.home_dir);
    let game = to_c(&dirs.game_dir);
    let ddf = to_c(&dirs.ddf_dir);
    let cache = to_c(&dirs.cache_dir);
    let save = to_c(&dirs.save_dir);
    let screenshot = to_c(&dirs.shot_dir);
    let config = to_c(&dirs.cfgfile);
    unsafe {
        bridge_set_directories(
            home.as_ptr(),
            game.as_ptr(),
            ddf.as_ptr(),
            cache.as_ptr(),
            save.as_ptr(),
            screenshot.as_ptr(),
            config.as_ptr(),
        )
    }
}

pub fn settings() -> bridge_settings_t {
    let mut settings = bridge_settings_t::default();
    unsafe { bridge_get_settings(&mut settings) };
    settings
}

pub fn set_settings(settings: &bridge_settings_t) {
    unsafe { bridge_set_settings(settings) }
}

/// What to do about mistakes in DDF which can be ignored.
pub fn ddf_strictness() -> Strictness {
    // SAFETY: only the main thread uses them
    match unsafe { (strict_errors, no_warnings) } {
        (true, _) => Strictness::Strict,
        (false, false) => Strictness::Warn,
        (false, true) => Strictness::Silent,
    }
}

/// Unknown things are no mistake.
pub fn ddf_is_lax() -> bool {
    // SAFETY: only the main thread uses it
    unsafe { lax_errors }
}

pub fn set_iwad_base(name: &CStr) {
    unsafe { bridge_set_iwad_base(name.as_ptr()) }
}

/// Starts a game with the options of the user.
pub fn new_game(skill: c_int, deathmatch: c_int, map: &[u8], bots: c_int, random_seed: c_int) {
    let map = to_c(map);
    let level = std::ptr::null();
    unsafe { bridge_new_game(skill, deathmatch, map.as_ptr(), bots, random_seed, level) }
}

/// Starts a game with the options of a demo.
pub fn new_game_with(level: &bridge_level_t, map: &[u8], bots: c_int, random_seed: c_int) {
    let map = to_c(map);
    let (skill, deathmatch) = (level.skill, level.deathmatch);
    unsafe { bridge_new_game(skill, deathmatch, map.as_ptr(), bots, random_seed, level) }
}

/// Name of the current level.  Only call this while a level is being played.
pub fn level_name() -> String {
    // SAFETY: the text is copied before C++ can change it
    let name = unsafe { CStr::from_ptr(bridge_level_name()) };
    name.to_string_lossy().into_owned()
}

/// Options of the current level.
pub fn level() -> bridge_level_t {
    let mut level = bridge_level_t::default();
    unsafe { bridge_get_level(&mut level) };
    level
}

/// Replaces what a player does in the next tic.
pub fn set_next_command(command: &bridge_command_t) {
    unsafe { bridge_set_next_command(command) }
}

/// What each player does in the next tic.
pub fn next_commands() -> Vec<bridge_command_t> {
    let mut commands = vec![bridge_command_t::default(); MAXPLAYERS];
    let count = unsafe { bridge_get_next_commands(commands.as_mut_ptr()) };
    commands.truncate(count as usize);
    commands
}

/// Handles input and networking.  Returns how many times to run the tickers,
/// and whether the game itself should advance.
pub fn N_TryRunTics() -> (c_int, bool) {
    let mut fresh = false;
    let count = unsafe { bridge_try_run_tics(&mut fresh) };
    (count, fresh)
}
