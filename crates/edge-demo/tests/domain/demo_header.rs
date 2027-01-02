//! Unit tests for `src/domain/demo_header.rs`.

use edge_demo::domain::PlayerKind;

use crate::common;

#[test]
fn the_same_game_has_no_differences() {
    let mut game = common::header();
    game.engine = "9.9".to_owned();
    assert!(common::header().differences(&game).is_empty());
}

#[test]
fn differences_have_both_values() {
    let mut game = common::header();
    game.files.pop();
    game.level = "E1M2".to_owned();
    game.players[1].kind = PlayerKind::Human;
    game.options[0].value = 0;
    game.options.pop();
    let result = common::header().differences(&game);
    assert_eq!(result.len(), 5);
    assert_eq!(result[0], "files: DOOM.WAD, my  maps é.wad in the demo, DOOM.WAD in the game");
    assert_eq!(result[1], "level: E1M1 in the demo, E1M2 in the game");
    assert!(result[2].starts_with("players: "));
    assert_eq!(result[3], "nomonsters: 1 in the demo, 0 in the game");
    assert_eq!(result[4], "menu_grav: -8 in the demo, none in the game");
}
