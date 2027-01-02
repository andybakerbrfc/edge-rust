//! Records demos with the whole game, compares them with the checksums of
//! `-record-state`, and plays them again.
//!
//! Also plays the demos in tests/demos/, which were recorded by hand.  As
//! soon as a tic differs, the gameplay has changed.  Their checksums were
//! calculated again when the C++ code changed to standard floating point, with
//! the same commands.
//!
//! As `tests/gameplay.rs`, these tests need the Doom WADs and OpenGL:
//!
//!     EDGE_TEST_DOOM=/path/to/DOOM.WAD EDGE_TEST_DOOM2=/path/to/DOOM2.WAD \
//!         cargo test --release --test demos -- --ignored

mod common;

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::Command;

use edge_demo::adapter::{BinaryDemoAdapter, TextDemoAdapter};
use edge_demo::domain::{Demo, PlayerKind};
use edge_demo::port::InboundDemoPort;

const TICS: usize = 105;

/// Ends the level after some time, like an exit switch.
const EXIT_SCRIPT: &str = "\
#VERSION 1.29
START_MAP E1M1
  RADIUS_TRIGGER 0 0 -1
    WAIT 95T
    EXITLEVEL
  END_RADIUS_TRIGGER
END_MAP
";

/// Returns the home directory with the files.
fn record_files(test: &str, format: &str) -> PathBuf {
    let home = common::new_home(&format!("demo-{test}-{format}"));
    let [script, states, file] = ["exit.rts", "state.txt", "demo"].map(|name| home.join(name));
    std::fs::write(&script, EXIT_SCRIPT).unwrap();
    common::run(
        common::game_with_bots("EDGE_TEST_DOOM", "1", &home)
            .arg("-file")
            .arg(&script)
            .arg("-fast")
            .arg("-record-state")
            .arg(&states)
            // the exit of the level has to end the game before this
            .args(["-record-tics", "1000"])
            .arg("-record")
            .arg(&file)
            .args(["-record-format", format]),
    );
    home
}

/// Returns the demo, and the checksums of `-record-state`.
fn record(test: &str, format: &str) -> (Demo, Vec<u64>) {
    let home = record_files(test, format);
    let file = BufReader::new(File::open(home.join("demo")).unwrap());
    let demo = match format {
        "text" => TextDemoAdapter::new(file).read(),
        _ => BinaryDemoAdapter::new(file).read(),
    };
    let states = std::fs::read_to_string(home.join("state.txt")).unwrap();
    let states = states.lines().map(|line| u64::from_str_radix(line, 16).unwrap());
    (demo.unwrap(), states.collect())
}

#[test]
#[ignore = "needs the WAD of Doom and OpenGL"]
fn the_demo_ends_with_the_level_and_has_the_state_of_each_tic() {
    let (demo, states) = record("state", "text");
    assert!(demo.level_exited);
    assert_eq!(demo.tics.len(), TICS);
    let hashes: Vec<u64> = demo.tics.iter().map(|tic| tic.state_hash).collect();
    assert_eq!(hashes, states);

    let header = &demo.header;
    assert_eq!((header.level.as_str(), header.skill, header.seed), ("E1M1", 4, 12345));
    assert!(header.files.contains(&"exit.rts".to_owned()));
    let option = |name| header.options.iter().find(|o| o.name == name).unwrap().value;
    assert_eq!((option("fastparm"), option("nomonsters"), option("sound")), (1, 0, 0));
    let kinds: Vec<PlayerKind> = header.players.iter().map(|player| player.kind).collect();
    assert_eq!(kinds, [PlayerKind::Human, PlayerKind::Bot, PlayerKind::Bot, PlayerKind::Bot]);

    // nobody controls the human player, but the bots move
    for tic in &demo.tics {
        let players: Vec<u8> = tic.commands.iter().map(|command| command.player).collect();
        assert_eq!(players, [0, 1, 2, 3]);
    }
    assert!(demo.tics.iter().all(|tic| tic.commands[0].forward == 0));
    assert!(demo.tics.iter().any(|tic| tic.commands[1].forward != 0));
}

#[test]
#[ignore = "needs the WAD of Doom and OpenGL"]
fn both_formats_contain_the_same() {
    assert_eq!(record("formats", "text").0, record("formats", "binary").0);
}

/// Plays a demo as fast as possible.  Returns whether the game ended without
/// error, and its messages.
fn play(command: &mut Command, demo: &Path) -> (bool, String) {
    let output = command.arg("-singletics").arg("-playdemo").arg(demo).output().unwrap();
    let messages = [output.stdout, output.stderr].concat();
    (output.status.success(), String::from_utf8_lossy(&messages).into_owned())
}

/// Plays the demo of `record_files`.
fn play_recorded(home: &Path) -> (bool, String) {
    // the level, skill and bots of the command line are different, and must
    // not be used
    let mut command = common::game_with_bots("EDGE_TEST_DOOM", "E1M2", home);
    command.args(["-skill", "1", "-file"]).arg(home.join("exit.rts"));
    play(&mut command, &home.join("demo"))
}

/// Plays a demo which was recorded by hand, in a larger window and with sound.
fn check(wad_variable: &str, map: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let home = common::new_home(&format!("demo-by-hand-{map}"));
    let mut command = common::game(wad_variable, &home);
    let (success, messages) = play(&mut command, &root.join(format!("tests/demos/{map}.txt")));
    assert!(success, "{map}: {messages}");
    assert!(messages.contains("The demo is complete."), "{map}: {messages}");
    assert!(!messages.contains("not the same as in the demo"), "{map}: {messages}");
}

/// The level ends at its exit.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map01_by_hand() {
    check("EDGE_TEST_DOOM2", "MAP01");
}

/// The player quits before the end of the level.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map07_by_hand() {
    check("EDGE_TEST_DOOM2", "MAP07");
}

/// The player quits before the end of the level.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom_e2m1_by_hand() {
    check("EDGE_TEST_DOOM", "E2M1");
}

/// The demo ends before the exit of the level.  It was recorded with -ffast-math, and
/// with standard floating point the same commands no longer reach the exit.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom_e2m8_by_hand() {
    check("EDGE_TEST_DOOM", "E2M8");
}

#[test]
#[ignore = "needs the WAD of Doom and OpenGL"]
fn demos_can_be_played() {
    for format in ["text", "binary"] {
        let (success, messages) = play_recorded(&record_files("play", format));
        assert!(success, "{messages}");
        assert!(messages.contains("The demo is complete."), "{messages}");
        assert!(!messages.contains("not the same as in the demo"), "{messages}");
    }
}

#[test]
#[ignore = "needs the WAD of Doom and OpenGL"]
fn playing_stops_at_the_first_difference() {
    let home = record_files("differs", "text");
    let text = std::fs::read_to_string(home.join("demo")).unwrap();
    // the human player walks in tic 50
    let changed: Vec<String> = text
        .lines()
        .map(|line| match line.starts_with("50 ") {
            true => line.replacen("| 0 0 ", "| 0 50 ", 1),
            false => line.to_owned(),
        })
        .collect();
    std::fs::write(home.join("demo"), changed.join("\n") + "\n").unwrap();
    let (success, messages) = play_recorded(&home);
    assert!(!success);
    assert!(messages.contains("differs from the demo in tic 50:"), "{messages}");
}
