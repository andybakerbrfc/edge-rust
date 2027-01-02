//! Unit tests for `src/play/p_enemy.rs`.

use edge::play::constants::{DI_EAST, DI_NODIR, DI_NORTH, DI_SOUTH, DI_SOUTHWEST, DI_WEST};
use edge::play::p_enemy::direction_speed;

#[test]
fn a_direction_has_a_movement() {
    assert_eq!(direction_speed(DI_EAST), (1.0, 0.0));
    assert_eq!(direction_speed(DI_NORTH), (0.0, 1.0));
    assert_eq!(direction_speed(DI_WEST), (-1.0, 0.0));
    assert_eq!(direction_speed(DI_SOUTH), (0.0, -1.0));
    assert_eq!(direction_speed(DI_SOUTHWEST), (-0.70710677, -0.70710677));
}

/// See bug 45 in docs/observed-bugs.md.
#[test]
fn without_a_direction_there_is_no_movement() {
    for dir in DI_NODIR..=12 {
        assert_eq!(direction_speed(dir), (0.0, 0.0));
    }
    assert_eq!(direction_speed(100), (0.0, 0.0));
}
