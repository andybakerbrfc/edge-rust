//! Unit tests for `src/service/game_target.rs`.

use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

#[test]
fn animations_and_positions_have_several_parts() {
    let text = "[A] FIRSTMAP=E1M1; PERCENT_SOUND=P; ANIM=#E1M2:X:5:10:20,Y:6:11:21,#END;
        MAP=E1M1:185:164,E1M2:148:143;";
    let definitions = load(&[(DefKind::Games, text)]);
    let game = &definitions.games[0];
    assert_eq!((game.first_map.as_str(), game.percent_sound.as_deref()), ("E1M1", Some("P")));
    let animation = &game.animations[0];
    assert_eq!(animation.level.as_deref(), Some("E1M2"));
    let frames: Vec<_> = animation.frames.iter().map(|f| (f.graphic.as_str(), f.tics)).collect();
    assert_eq!(frames, [("X", 5), ("Y", 6)]);
    let maps: Vec<_> = game.map_positions.iter().map(|m| (m.name.as_str(), m.x, m.y)).collect();
    assert_eq!(maps, [("E1M1", 185, 164), ("E1M2", 148, 143)]);
}

#[test]
fn a_template_is_an_earlier_game() {
    let text = "[A] FIRSTMAP=E1M1; [B] TEMPLATE=A;";
    let definitions = load(&[(DefKind::Games, text)]);
    let copy = &definitions.games[1];
    assert_eq!((copy.name.as_str(), copy.first_map.as_str()), ("B", "E1M1"));
    let error = apply_error(DefKind::Games, "[A] TEMPLATE=A;");
    assert_eq!(error, "Unknown game template: 'A'");
}
