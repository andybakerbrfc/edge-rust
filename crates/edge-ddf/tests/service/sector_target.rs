//! Unit tests for `src/service/sector_target.rs`.

use edge_core::domain::{SectorFlags, SectorType};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

fn sectors(text: &str) -> Vec<SectorType> {
    load(&[(DefKind::Sectors, text)]).sectors
}

#[test]
fn a_template_copies_everything_but_the_number() {
    let list = sectors("[7] GRAVITY=2; SPECIAL=SWIM,NO_AIRLESS; DAMAGE=5; [8] TEMPLATE=7;");
    let [first, second] = list.as_slice() else { panic!() };
    assert_eq!((second.number, second.gravity, second.damage.nominal), (8, 2.0, 5.0));
    assert_eq!(first.special, SectorFlags::SWIMMING);
    assert_eq!(first, &SectorType { number: 7, ..second.clone() });
}

#[test]
fn the_old_field_crush_sets_both_planes() {
    let sector = &sectors("[7] CRUSH=X;")[0];
    assert_eq!((sector.floor.crush_damage, sector.ceiling.crush_damage), (10, 10));
}

#[test]
fn clear_all_forgets_all_sectors() {
    let definitions = load(&[(DefKind::Sectors, "[7]"), (DefKind::Sectors, "#CLEARALL\n[8]")]);
    assert_eq!(definitions.sectors.len(), 1);
}

#[test]
fn numbers_must_be_positive_and_known() {
    for (text, message) in [
        ("[X]", "Bad sectortype number in sectors.ddf: X"),
        ("[++5]", "Unknown sectortype to extend: 5"),
        ("[5] TEMPLATE=0;", "Bad sectortype number for template: 0"),
        ("[5] TEMPLATE=5;", "Unknown sector template: '5'"),
    ] {
        assert_eq!(apply_error(DefKind::Sectors, text), message);
    }
}
