//! Unit tests for `src/service/open_lists.rs`.

use edge_lump::domain::{ArchiveKind, LumpId, LumpKind, LumpList};
use edge_lump::service::LumpService;

use crate::common::{Lumps, name, service};

fn kinds(archive: ArchiveKind, lumps: Lumps) -> Vec<LumpKind> {
    service(&[(archive, lumps)]).lumps().iter().map(|l| l.kind).collect()
}

#[test]
fn markers_give_the_lumps_between_them_their_kind() {
    use LumpKind::*;
    for (start, end, kind) in [
        ("S_START", "S_END", Sprite),
        ("F_START", "F_END", Flat),
        ("P_START", "P_END", Patch),
        ("C_START", "C_END", Colourmap),
        ("TX_START", "TX_END", Texture),
        ("HI_START", "HI_END", HighResolution),
    ] {
        let lumps = [("A", "a"), (start, ""), ("B", "b"), ("EMPTY", ""), (end, ""), ("C", "c")];
        let expected = [Normal, Marker, kind, Normal, Marker, Normal];
        assert_eq!(kinds(ArchiveKind::Main, &lumps), expected, "{start}");
    }
}

#[test]
fn double_letter_markers_get_the_normal_name() {
    let lumps = service(&[(ArchiveKind::AddOn, &[("SS_START", ""), ("A", "a"), ("ss_end", "")])]);
    assert_eq!(lumps.find(name("S_START")), Some(LumpId(0)));
    assert_eq!(lumps.find(name("S_END")), Some(LumpId(2)));
    assert_eq!(lumps.find(name("SS_START")), None);
    assert_eq!(lumps.lumps()[1].kind, LumpKind::Sprite);
}

#[test]
fn inner_markers_are_not_part_of_the_list() {
    let lumps = [("F_START", ""), ("F1_START", "x"), ("A", "a"), ("F_END", "")];
    assert_eq!(kinds(ArchiveKind::Main, &lumps)[1..3], [LumpKind::Normal, LumpKind::Flat]);
}

#[test]
fn a_list_ends_with_its_archive() {
    let lumps = service(&[
        (ArchiveKind::AddOn, &[("F_START", ""), ("A", "a")]),
        (ArchiveKind::AddOn, &[("B", "b")]),
    ]);
    assert_eq!(lumps.lumps()[2].kind, LumpKind::Normal);
}

#[test]
fn definitions_in_the_main_wad_are_normal_lumps() {
    let lumps = [("DDFTHING", "x"), ("RSCRIPT", "x")];
    assert_eq!(kinds(ArchiveKind::Main, &lumps), [LumpKind::Normal; 2]);
    assert_eq!(kinds(ArchiveKind::AddOn, &lumps), [LumpKind::Definition; 2]);
}

#[test]
fn special_lumps_other_than_markers_must_be_in_upper_case() {
    use LumpKind::*;
    let lumps = [("PLAYPAL", "x"), ("playpal", "x"), ("SWITCHES", "x"), ("s_skin01", "x")];
    assert_eq!(kinds(ArchiveKind::AddOn, &lumps), [TextureData, Normal, Definition, Marker]);
}

#[test]
fn a_lump_can_be_in_two_lists() {
    let lumps = service(&[(
        ArchiveKind::Main,
        &[("S_START", ""), ("F_START", ""), ("A", "a"), ("EMPTY", ""), ("S_END", ""), ("B", "b")],
    )]);
    assert_eq!(lumps.lumps()[2].kind, LumpKind::Flat);
    assert_eq!(lumps.list(0, LumpList::Sprites), [LumpId(2)]);
    assert_eq!(lumps.list(0, LumpList::Flats), [LumpId(2), LumpId(5)]);
}
