//! Unit tests for `src/settings.rs`.

mod common;

use common::args;
use edge::settings::{FirstAction, Settings, turbo_scale};

fn start() -> Settings {
    Settings {
        screen_width: 640,
        screen_height: 480,
        screen_bits: 32,
        fullscreen: true,
        aggression: -1,
        ddf_strict: -1,
        ddf_lax: -1,
        ddf_quiet: -1,
        ..Settings::default()
    }
}

fn with(list: &[&str]) -> Settings {
    let mut settings = start();
    settings.apply(&args(list));
    settings
}

#[test]
fn nothing_changes_without_options() {
    assert_eq!(with(&[]), start());
}

#[test]
fn screen_size() {
    let s = with(&["-width", "800", "-height", "600"]);
    assert_eq!((s.screen_width, s.screen_height), (800, 600));
    let s = with(&["-width", "800", "-res", "1024", "768"]);
    assert_eq!((s.screen_width, s.screen_height), (1024, 768));
    // incomplete
    let s = with(&["-res", "1024"]);
    assert_eq!((s.screen_width, s.screen_height), (640, 480));
}

#[test]
fn colour_depth() {
    for (value, bits) in [("2", 16), ("4", 32), ("1", 15), ("16", 16), ("99", 32), ("x", 15)] {
        assert_eq!(with(&["-bpp", value]).screen_bits, bits, "-bpp {value}");
    }
}

#[test]
fn switches_with_negative_settings() {
    assert!(with(&["-nosound"]).nosound);
    assert!(with(&["-nomonsters"]).flags.nomonsters);
    assert!(!with(&["-sound", "-monsters"]).nosound);
    assert!(!with(&["-windowed"]).fullscreen);
    assert!(with(&["-windowed", "-fullscreen"]).fullscreen);
    assert!(!with(&["-nofullscreen"]).fullscreen);
    assert_eq!(with(&["-nowarn"]).ddf_quiet, 1);
    assert_eq!(with(&["-warn"]).ddf_quiet, 0);
}

#[test]
fn respawning() {
    let flags = with(&["-respawn"]).flags;
    assert!(flags.respawn && !flags.res_respawn);
    let flags = with(&["-newnmrespawn"]).flags;
    assert!(flags.respawn && flags.res_respawn);
}

#[test]
fn screenshots_use_single_tics() {
    let s = with(&["-screenshot", "35"]);
    assert_eq!((s.screenshot_rate, s.singletics), (35, true));
    assert!(!with(&["-screenshot", "35", "-nosingletics"]).singletics);
}

#[test]
fn sprite_kludge() {
    assert_eq!(with(&["-spritekludge"]).sprite_kludge, 1);
    assert_eq!(with(&["-spritekludge", "3"]).sprite_kludge, 3);
    assert_eq!(with(&["-spritekludge", "-fast"]).sprite_kludge, 1);
}

#[test]
fn turbo() {
    assert_eq!(turbo_scale(&args(&[])), None);
    assert_eq!(turbo_scale(&args(&["-turbo"])), Some(200));
    assert_eq!(turbo_scale(&args(&["-turbo", "150"])), Some(150));
    assert_eq!(turbo_scale(&args(&["-turbo", "9999"])), Some(400));
    assert_eq!(turbo_scale(&args(&["-turbo", "-fast"])), Some(10));
}

fn first(list: &[&str]) -> FirstAction {
    FirstAction::from_args(&args(list)).unwrap()
}

#[test]
fn title_or_saved_game() {
    assert_eq!(first(&[]), FirstAction::ShowTitle);
    assert_eq!(first(&["-deathmatch"]), FirstAction::ShowTitle);
    assert_eq!(
        first(&["-loadgame", "3", "-warp", "E1M1"]),
        FirstAction::LoadGame(3)
    );
    assert!(FirstAction::from_args(&args(&["-playdemo", "x"])).is_err());
}

#[test]
fn new_games() {
    let game = |skill, deathmatch, map: &str, bots| FirstAction::NewGame {
        skill,
        deathmatch,
        map: map.as_bytes().to_vec(),
        bots,
    };
    assert_eq!(first(&["-warp", "MAP07"]), game(2, 0, "MAP07", 0));
    assert_eq!(first(&["-skill", "5"]), game(4, 0, "1", 0));
    assert_eq!(
        first(&["-warp", "E1M1", "-bots", "3", "-deathmatch", "-fast"]),
        game(2, 1, "E1M1", 3)
    );
    assert_eq!(first(&["-warp", "1", "-deathmatch", "3"]), game(2, 3, "1", 0));
    assert_eq!(first(&["-warp", "1", "-altdeath"]), game(2, 2, "1", 0));
}
