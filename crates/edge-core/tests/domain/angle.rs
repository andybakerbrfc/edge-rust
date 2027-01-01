//! Unit tests for `src/domain/angle.rs`.

use edge_core::domain::Angle;

#[test]
fn degrees_become_a_part_of_a_turn() {
    assert_eq!(Angle::from_degrees(90.0), Angle::QUARTER);
    assert_eq!(Angle::from_degrees(180.0), Angle::HALF);
    assert_eq!(Angle::from_degrees(-90.0), Angle(0xc000_0000));
    assert_eq!(Angle::QUARTER.to_degrees(), 90.0);
}

#[test]
fn several_turns_are_like_one() {
    assert_eq!(Angle::from_degrees(450.0), Angle::QUARTER);
    assert_eq!(Angle::from_degrees(1e20), Angle::ZERO);
}

#[test]
fn the_tangent_is_the_slope() {
    assert_eq!(Angle::from_degrees(45.0).tangent(), 1.0);
    assert_eq!(Angle::ZERO.tangent(), 0.0);
}

#[test]
fn the_direction_from_one_point_to_another() {
    let degrees = |x: f32, y: f32| {
        Angle::between(10.0, 20.0, 10.0 + x, 20.0 + y).to_degrees().round()
    };
    assert_eq!(degrees(1.0, 0.0), 0.0);
    assert_eq!(degrees(3.0, 3.0), 45.0);
    assert_eq!(degrees(0.0, 2.0), 90.0);
    assert_eq!(degrees(-3.0, 3.0), 135.0);
    assert_eq!(degrees(-1.0, 0.0), 180.0);
    assert_eq!(degrees(0.0, -5.0), 270.0);
    assert_eq!(degrees(1.0, -1.0), 315.0);
    assert_eq!(Angle::between(1.0, 1.0, 1.0, 1.0), Angle::ZERO);
}
