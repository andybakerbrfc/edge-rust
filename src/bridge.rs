//! The C++ functions which the Rust code calls (cpp/src/e_bridge.cc).
//!
//! Those functions stop any C++ exception from reaching Rust, and none of
//! them keeps a pointer it is given.

#![allow(non_snake_case)]

use std::ffi::{CStr, c_char, c_int};

use crate::c_text::to_c;
use crate::directories::Directories;
use crate::settings::bridge_settings_t;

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
    unsafe fn bridge_add_file(name: *const c_char, kind: c_int);
    unsafe fn bridge_set_iwad_base(name: *const c_char);
    unsafe fn bridge_new_game(
        skill: c_int,
        deathmatch: c_int,
        map: *const c_char,
        bots: c_int,
    );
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
    pub safe fn bridge_global_progress(step: c_int, size: c_int, total: c_int);
    pub safe fn bridge_turbo_message(scale: c_int);
    pub safe fn bridge_set_turbo(scale: c_int);

    // startup steps, in the order they are used
    pub safe fn bridge_ddf_init();
    pub safe fn bridge_rad_init();
    pub safe fn bridge_w_init_files();
    pub safe fn bridge_v_init_palette();
    pub safe fn bridge_hu_init();
    pub safe fn bridge_w_init_flats();
    pub safe fn bridge_w_init_textures();
    pub safe fn bridge_con_start();
    pub safe fn bridge_verify_edge_wad();
    pub safe fn bridge_m_init_con_vars();
    pub safe fn bridge_w_read_ddf();
    pub safe fn bridge_ddf_clean_up();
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

    // used when quitting
    pub safe fn bridge_quit_net_game();
    pub safe fn bridge_stop_music();
    pub safe fn bridge_sound_shutdown();
    pub safe fn bridge_sleep(milliseconds: c_int);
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

/// Adds a WAD or other data file to the list of files to load.
pub fn W_AddRawFilename(name: &[u8], kind: crate::game_files::filekind_e) {
    let name = to_c(name);
    unsafe { bridge_add_file(name.as_ptr(), kind as c_int) }
}

pub fn set_iwad_base(name: &CStr) {
    unsafe { bridge_set_iwad_base(name.as_ptr()) }
}

pub fn new_game(skill: c_int, deathmatch: c_int, map: &[u8], bots: c_int) {
    let map = to_c(map);
    unsafe { bridge_new_game(skill, deathmatch, map.as_ptr(), bots) }
}

/// Handles input and networking.  Returns how many times to run the tickers,
/// and whether the game itself should advance.
pub fn N_TryRunTics() -> (c_int, bool) {
    let mut fresh = false;
    let count = unsafe { bridge_try_run_tics(&mut fresh) };
    (count, fresh)
}
