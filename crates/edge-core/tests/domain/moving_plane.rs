//! Unit tests for `src/domain/moving_plane.rs`.

use edge_core::domain::{HeightBase, MovingPlane, PlaneDefault};

#[test]
fn planes_of_lines_have_other_defaults_than_those_of_sectors() {
    let line = MovingPlane::new(PlaneDefault::CeilingLine);
    assert!(line.is_ceiling && line.other_reference.ceiling);
    assert_eq!((line.speed_up, line.other_reference.base), (-1.0, HeightBase::Current));

    let floor = MovingPlane::new(PlaneDefault::FloorLine);
    assert!(floor.other_reference.highest && floor.other_reference.include);

    let sector = MovingPlane::new(PlaneDefault::FloorSector);
    assert_eq!((sector.speed_up, sector.is_ceiling), (0.0, false));
    assert_eq!(sector.other_reference.base, HeightBase::Absolute);
}
