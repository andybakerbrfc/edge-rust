//! Helpers shared by several test files.

// not every test uses all of them
#![allow(dead_code)]

use edge_demo::domain::{Demo, DemoHeader, DemoPlayer, DemoTic, GameOption, PlayerKind, TicCommand};
use edge_demo::port::OutboundDemoPort;

pub fn header() -> DemoHeader {
    DemoHeader {
        engine: "1.35.0".to_owned(),
        files: vec!["DOOM.WAD".to_owned(), "my  maps é.wad".to_owned()],
        level: "E1M1".to_owned(),
        skill: 4,
        deathmatch: 0,
        seed: -12345,
        players: vec![
            DemoPlayer { number: 0, kind: PlayerKind::Human },
            DemoPlayer { number: 3, kind: PlayerKind::Bot },
        ],
        options: vec![
            GameOption { name: "nomonsters".to_owned(), value: 1 },
            GameOption { name: "menu_grav".to_owned(), value: -8 },
        ],
    }
}

/// Uses the limits of every value.
pub fn demo(level_exited: bool) -> Demo {
    Demo {
        header: header(),
        tics: vec![
            DemoTic {
                effects_random: 255,
                commands: vec![
                    TicCommand {
                        player: 0,
                        forward: -128,
                        side: 127,
                        upward: -1,
                        turn: i16::MIN,
                        look: i16::MAX,
                        buttons: 255,
                        extended_buttons: 128,
                    },
                    TicCommand { player: 3, ..TicCommand::default() },
                ],
                state_hash: 0x0123_4567_89ab_cdef,
            },
            DemoTic { effects_random: 0, commands: Vec::new(), state_hash: u64::MAX },
        ],
        level_exited,
    }
}

pub fn write(port: &mut dyn OutboundDemoPort, demo: &Demo) {
    port.write_header(&demo.header).unwrap();
    for tic in &demo.tics {
        port.write_tic(tic).unwrap();
    }
    if demo.level_exited {
        port.write_level_exit().unwrap();
    }
}
