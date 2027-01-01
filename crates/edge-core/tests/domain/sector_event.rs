//! Unit tests for `src/domain/sector_event.rs`.

use edge_core::domain::{
    ExtraFloorStore, Plane, SectorAppearance, SectorEvent, SectorId, SlopePlane, SurfaceAppearance,
    SurfaceEvent,
};

#[test]
fn every_change_is_reported_once() {
    let surfaces = [SurfaceAppearance::new(None), SurfaceAppearance::new(None)];
    let mut sector = SectorAppearance::new(SectorId(0), 0, [0.0, 128.0], surfaces, 160);
    let slope = SlopePlane { x1: 0.0, y1: 0.0, dz1: 0.0, x2: 64.0, y2: 0.0, dz2: 8.0 };
    let change = SurfaceEvent::OffsetChanged([1.0, 2.0]);
    let changes = [
        SectorEvent::HeightChanged { plane: Plane::Floor, height: 8.0 },
        SectorEvent::HeightChanged { plane: Plane::Ceiling, height: 64.0 },
        SectorEvent::SurfaceChanged { plane: Plane::Floor, change: change.clone() },
        SectorEvent::SurfaceChanged { plane: Plane::Ceiling, change },
        SectorEvent::SlopeChanged { plane: Plane::Floor, slope: Some(slope) },
        SectorEvent::SlopeChanged { plane: Plane::Ceiling, slope: Some(slope) },
        SectorEvent::LightChanged(255),
        SectorEvent::ColourmapChanged(Some("WATER".to_owned())),
        SectorEvent::ExtraFloorsChanged(ExtraFloorStore::none(SectorId(1))),
    ];
    for change in changes {
        assert!(sector.apply(&change), "{change:?}");
        assert!(!sector.apply(&change), "{change:?}");
    }
    assert_eq!((sector.height(Plane::Floor), sector.height(Plane::Ceiling)), (8.0, 64.0));
    assert_eq!(sector.surface(Plane::Ceiling).offset, [1.0, 2.0]);
}
