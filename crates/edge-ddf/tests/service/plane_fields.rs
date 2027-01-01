//! Unit tests for `src/service/plane_fields.rs`.

use edge_core::domain::{ExitKind, HeightBase, LightKind, MovementKind, SectorType};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

fn sector(fields: &str) -> SectorType {
    load(&[(DefKind::Sectors, &format!("[1] {fields}"))]).sectors.remove(0)
}

#[test]
fn floors_and_ceilings_have_the_same_fields() {
    let text = "FLOOR.TYPE=PLAT; FLOOR.SPEED_UP=4; FLOOR.TEXTURE=FLAT1; FLOOR.PAUSE_TIME=3;
        CEILING.TYPE=MOVE; CEILING.SFX_UP=P;";
    let sector = sector(text);
    assert_eq!((sector.floor.kind, sector.ceiling.kind), (MovementKind::Plat, MovementKind::Once));
    assert_eq!((sector.floor.speed_up, sector.floor.pause_time), (4.0, 105));
    assert_eq!(sector.floor.texture, "FLAT1");
    assert_eq!(sector.ceiling.up_sound.as_deref(), Some("P"));
}

#[test]
fn a_height_can_be_measured_from_other_sectors() {
    let next = sector("FLOOR.DEST_REF=NEXTLOWESTFLOOR;").floor.destination_reference;
    assert!(next.base == HeightBase::Surrounding && next.next && next.highest);
    assert!(!next.include && !next.ceiling);

    let included = sector("FLOOR.DEST_REF=HISURROUNDINGCEILING,INCLUDE;");
    assert!(included.floor.destination_reference.include);
    let excluded = sector("FLOOR.DEST_REF=LOSURROUNDINGFLOOR,EXCLUDE;");
    assert!(!excluded.floor.destination_reference.include);
}

#[test]
fn exits_and_lights_have_names() {
    let sector = sector("EXIT=SECRET; LIGHT_TYPE=FLICKER;");
    assert_eq!((sector.exit, sector.light.kind), (ExitKind::Secret, LightKind::FireFlicker));
}

#[test]
fn unknown_names_are_mistakes() {
    for (field, message) in [
        ("FLOOR.TYPE=X;", "Unknown Movement type: X"),
        ("FLOOR.DEST_REF=X;", "Unknown Reference Point: X"),
        ("EXIT=X;", "Unknown Exit type: X"),
        ("LIGHT_TYPE=X;", "Unknown light type: X"),
    ] {
        assert_eq!(apply_error(DefKind::Sectors, &format!("[1] {field}")), message);
    }
}
