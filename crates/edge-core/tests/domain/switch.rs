//! Unit tests for `src/domain/switch.rs`.

use edge_core::domain::Switch;

#[test]
fn a_new_switch_is_silent_and_stays_pressed_for_a_second() {
    let switch = Switch::new("A".to_owned());
    assert_eq!((switch.on_sound, switch.off_sound, switch.time), (None, None, 35));
}
