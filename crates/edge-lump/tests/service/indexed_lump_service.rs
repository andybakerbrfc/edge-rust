//! Unit tests for `src/service/indexed_lump_service.rs`.

use edge_lump::domain::{ArchiveKind, LumpError, LumpId, LumpList, TextureLumps};
use edge_lump::service::LumpService;

use crate::common::{name, service};

fn text(service: &impl LumpService, lump: &str) -> String {
    let id = service.find(name(lump)).unwrap();
    String::from_utf8(service.read(id).unwrap().to_vec()).unwrap()
}

#[test]
fn a_later_archive_replaces_lumps() {
    let lumps = service(&[
        (ArchiveKind::Main, &[("A", "a1"), ("B", "b1")]),
        (ArchiveKind::AddOn, &[("C", "c2"), ("b", "b2")]),
    ]);
    assert_eq!(text(&lumps, "A"), "a1");
    assert_eq!(text(&lumps, "B"), "b2");
    assert_eq!(text(&lumps, "C"), "c2");
    assert_eq!(lumps.find(name("D")), None);
    // the replaced one can still be read by its number
    assert_eq!(*lumps.read(LumpId(1)).unwrap(), *b"b1");
    assert_eq!(lumps.lumps()[3].archive, 1);
}

#[test]
fn the_kind_does_not_matter_between_archives() {
    let lumps = service(&[
        (ArchiveKind::Main, &[("P_START", ""), ("A", "patch"), ("P_END", "")]),
        (ArchiveKind::AddOn, &[("A", "normal")]),
    ]);
    assert_eq!(text(&lumps, "A"), "normal");
}

#[test]
fn in_one_archive_the_kind_decides_and_then_the_position() {
    let lumps = service(&[(
        ArchiveKind::Main,
        &[("P_START", ""), ("A", "patch"), ("P_END", ""), ("A", "normal"), ("B", "1"), ("B", "2")],
    )]);
    assert_eq!(text(&lumps, "A"), "patch");
    assert_eq!(text(&lumps, "B"), "2");
}

#[test]
fn an_unknown_number_is_an_error() {
    assert!(matches!(service(&[]).read(LumpId(0)), Err(LumpError::NoSuchLump)));
}

#[test]
fn a_patch_is_preferred_to_other_lumps_of_the_same_archive() {
    let lumps = service(&[(
        ArchiveKind::AddOn,
        &[("P_START", ""), ("A", "patch"), ("P_END", ""), ("A", "normal")],
    )]);
    assert_eq!(lumps.find_patch(name("A")), Some(LumpId(1)));
    assert_eq!(lumps.find_graphic(name("A")), Some(LumpId(3)));
}

#[test]
fn flats_and_replacements_are_not_graphics_or_patches() {
    let lumps = service(&[
        (ArchiveKind::Main, &[("A", "normal")]),
        (
            ArchiveKind::AddOn,
            &[("F_START", ""), ("A", "flat"), ("B", "flat"), ("F_END", ""), ("HI_START", ""),
              ("A", "high"), ("HI_END", "")],
        ),
    ]);
    assert_eq!(lumps.find(name("A")), Some(LumpId(6)));
    assert_eq!(lumps.find_patch(name("A")), Some(LumpId(0)));
    assert_eq!(lumps.find_graphic(name("A")), Some(LumpId(0)));
    assert_eq!(lumps.find_patch(name("B")), None);
    assert_eq!(lumps.find_graphic(name("B")), None);
}

#[test]
fn sprites_are_sorted_and_flats_are_not() {
    let lumps = service(&[(
        ArchiveKind::Main,
        &[("S_START", ""), ("TROOB1", "1"), ("TROOA1", "2"), ("TROOB1", "3"), ("S_END", ""),
          ("F_START", ""), ("NUKAGE2", "x"), ("NUKAGE1", "x"), ("F_END", "")],
    )]);
    // the last of two sprites with the same name comes first
    assert_eq!(lumps.list(0, LumpList::Sprites), [LumpId(2), LumpId(3), LumpId(1)]);
    assert_eq!(lumps.list(0, LumpList::Flats), [LumpId(6), LumpId(7)]);
    assert_eq!(lumps.list(0, LumpList::Patches), []);
}

#[test]
fn an_animated_flat_is_a_part_of_the_newest_list_with_both_ends() {
    let lumps = service(&[
        (
            ArchiveKind::Main,
            &[("F_START", ""), ("A1", "x"), ("A2", "x"), ("A3", "x"), ("B", "x"), ("F_END", "")],
        ),
        (ArchiveKind::AddOn, &[("F_START", ""), ("A3", "x"), ("A1", "x"), ("F_END", "")]),
    ]);
    let find = |start, end| lumps.find_flat_sequence(name(start), name(end));
    // the add-on has both, but in the wrong order
    assert_eq!(find("A1", "A3"), Some(&[LumpId(1), LumpId(2), LumpId(3)][..]));
    assert_eq!(find("A3", "A1"), Some(&[LumpId(7), LumpId(8)][..]));
    assert_eq!(find("A1", "C"), None);
    assert_eq!(find("B", "B"), None);
}

#[test]
fn missing_patch_names_are_taken_from_an_earlier_add_on() {
    let lumps = service(&[
        (ArchiveKind::Main, &[("PLAYPAL", "x"), ("PNAMES", "x"), ("TEXTURE1", "x")]),
        (ArchiveKind::AddOn, &[("TEXTURE1", "x")]),
        (ArchiveKind::AddOn, &[("PNAMES", "x")]),
        (ArchiveKind::AddOn, &[("TEXTURE2", "x")]),
        (ArchiveKind::AddOn, &[("OTHER", "x")]),
    ]);
    let all = TextureLumps {
        palette: Some(LumpId(0)),
        pnames: Some(LumpId(1)),
        texture1: Some(LumpId(2)),
        texture2: None,
    };
    let none = TextureLumps::default();
    assert_eq!(lumps.texture_lumps(0), all);
    // as in C++, the first archive is not used for this
    assert_eq!(lumps.texture_lumps(1), TextureLumps { texture1: Some(LumpId(3)), ..none });
    assert_eq!(
        lumps.texture_lumps(3),
        TextureLumps { pnames: Some(LumpId(4)), texture2: Some(LumpId(5)), ..none }
    );
    assert_eq!(lumps.texture_lumps(4), none);
}

#[test]
fn an_image_uses_the_closest_palette_except_the_global_one() {
    let lumps = service(&[
        (ArchiveKind::Main, &[("PLAYPAL", "x"), ("A", "x")]),
        (ArchiveKind::AddOn, &[("B", "x")]),
        (ArchiveKind::AddOn, &[("PLAYPAL", "x"), ("C", "x")]),
        (ArchiveKind::SingleLump, &[("PLAYPAL", "x")]),
        (ArchiveKind::AddOn, &[("D", "x")]),
    ]);
    let palette = |lump| lumps.palette_for(lumps.find(name(lump)).unwrap());
    assert_eq!(palette("A"), None);
    assert_eq!(palette("B"), None);
    assert_eq!(palette("C"), Some(LumpId(3)));
    // a palette which is a file by itself does not count
    assert_eq!(palette("D"), Some(LumpId(3)));
}
