//! Unit tests for `src/service/level_target.rs`.

use edge_core::domain::LevelSettings;
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

#[test]
fn settings_are_forced_or_left_to_the_user() {
    let text = "[E1M1] EPISODE=A; SPECIAL=JUMPING,NO_MLOOK,CHEATS,USER_CHEATS; END.TEXT=FOO;";
    let definitions = load(&[(DefKind::Levels, text)]);
    let level = &definitions.levels[0];
    assert_eq!(level.force_on, LevelSettings::JUMPING);
    assert_eq!(level.force_off, LevelSettings::MLOOK);
    assert_eq!((level.end.text.as_str(), level.pre.text.as_str()), ("FOO", ""));
}

/// Number 13 in `docs/observed-bugs.md`.
#[test]
fn earlier_levels_are_never_found() {
    let text = "[E1M1] EPISODE=A; [E1M1] EPISODE=B;";
    assert_eq!(load(&[(DefKind::Levels, text)]).levels.len(), 2);
    let error = apply_error(DefKind::Levels, "[E1M1] EPISODE=A; [++E1M1] PARTIME=5;");
    assert_eq!(error, "Unknown level to extend: E1M1");
    let error = apply_error(DefKind::Levels, "[E1M1] EPISODE=A; [E1M2] TEMPLATE=E1M1;");
    assert_eq!(error, "Unknown level template: 'E1M1'");
}

#[test]
fn a_level_needs_an_episode() {
    let error = apply_error(DefKind::Levels, "[E1M1] PARTIME=5;");
    assert_eq!(error, "Level entry must have an EPISODE name!");
}
