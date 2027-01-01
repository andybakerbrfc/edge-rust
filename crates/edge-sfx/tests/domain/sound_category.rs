//! Unit tests for `src/domain/sound_category.rs`.

use edge_core::domain::{PlayerId, SoundRole};
use edge_sfx::domain::SoundCategory;

#[test]
fn only_the_displayed_player_has_an_own_category() {
    let (me, other) = (PlayerId(1), PlayerId(0));
    let category = |role| SoundCategory::of(role, me);
    assert_eq!(category(SoundRole::Player(me)), SoundCategory::Player);
    assert_eq!(category(SoundRole::Weapon(me)), SoundCategory::Weapon);
    assert_eq!(category(SoundRole::Player(other)), SoundCategory::Opponent);
    assert_eq!(category(SoundRole::Weapon(other)), SoundCategory::Opponent);
    assert_eq!(category(SoundRole::Monster), SoundCategory::Monster);
}

#[test]
fn own_sounds_have_no_direction() {
    assert!(!SoundCategory::Interface.is_positional());
    assert!(!SoundCategory::Weapon.is_positional());
    assert!(SoundCategory::Opponent.is_positional());
    assert!(SoundCategory::Level.is_positional());
}
