//! Unit tests for `src/domain/line_event.rs`.

use edge_core::domain::{
    LineAppearance, LineEvent, LineId, LineTypeId, MapLineFlags, SectorId, SideAppearance,
    SurfaceAppearance, SurfaceEvent, WallPart,
};

fn side() -> Option<SideAppearance> {
    let surface = SurfaceAppearance::new(None);
    Some(SideAppearance {
        top: surface.clone(),
        middle: surface.clone(),
        bottom: surface,
        sector: SectorId(0),
        middle_offset: 0.0,
    })
}

#[test]
fn every_change_is_reported_once() {
    let mut line = LineAppearance::new(MapLineFlags::NONE, [side(), side()]);
    let change = SurfaceEvent::OffsetChanged([1.0, 2.0]);
    let changes = [
        LineEvent::SurfaceChanged { side: 0, part: WallPart::Top, change: change.clone() },
        LineEvent::SurfaceChanged { side: 0, part: WallPart::Middle, change: change.clone() },
        LineEvent::SurfaceChanged { side: 1, part: WallPart::Bottom, change },
        LineEvent::FlagsChanged(MapLineFlags::MIRROR),
        LineEvent::TypeChanged(Some(LineTypeId(4))),
        LineEvent::BlockedChanged(true),
        LineEvent::SlidingDoorChanged(Some(LineTypeId(4))),
        LineEvent::Opened(12.0),
        LineEvent::PortalLinked(Some(LineId(9))),
    ];
    for change in changes {
        assert!(line.apply(&change), "{change:?}");
        assert!(!line.apply(&change), "{change:?}");
    }
    let [Some(front), Some(back)] = &line.sides else { panic!() };
    assert_eq!(front.surface(WallPart::Top).offset, [1.0, 2.0]);
    assert_eq!(front.surface(WallPart::Bottom).offset, [0.0, 0.0]);
    assert_eq!(back.surface(WallPart::Bottom).offset, [1.0, 2.0]);
}

#[test]
fn a_line_with_one_side_is_blocked_and_ignores_the_other_side() {
    let mut line = LineAppearance::new(MapLineFlags::NONE, [side(), None]);
    assert!(line.blocked);
    let change = SurfaceEvent::TranslucencyChanged(0.5);
    assert!(!line.apply(&LineEvent::SurfaceChanged { side: 1, part: WallPart::Top, change }));
}

#[test]
fn only_some_flags_can_be_seen() {
    let flags = MapLineFlags::from_bits(0xffff_ffff).visible();
    assert!(flags.contains(MapLineFlags::SECRET.and(MapLineFlags::UPPER_UNPEGGED)));
    assert!(!flags.intersects(MapLineFlags::BLOCKING.and(MapLineFlags::TWO_SIDED)));
    assert_eq!(flags, MapLineFlags::VISIBLE);
}
