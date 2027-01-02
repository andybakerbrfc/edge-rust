//! Unit tests for `src/service/level_markers.rs`.

use edge_lump::domain::{ArchiveKind, LumpId};
use edge_lump::service::LumpService;

use crate::common::{FakeGlNodes, name, service, service_with_nodes};

const LEVEL: [&str; 4] = ["THINGS", "LINEDEFS", "SIDEDEFS", "VERTEXES"];
const GL_NODES: [&str; 4] = ["GL_VERT", "GL_SEGS", "GL_SSECT", "GL_NODES"];

/// Positions of the level markers in an archive with these lumps.
fn markers(groups: &[(&str, &[&str])]) -> Vec<LumpId> {
    let mut lumps = Vec::new();
    for (marker, parts) in groups {
        lumps.push((*marker, ""));
        lumps.extend(parts.iter().map(|part| (*part, "x")));
    }
    service(&[(ArchiveKind::AddOn, &lumps)]).level_markers(0).to_vec()
}

#[test]
fn a_level_is_found_by_the_lumps_after_it() {
    assert_eq!(markers(&[("A", &[]), ("MAP01", &LEVEL), ("ANY", &LEVEL)]), [LumpId(1), LumpId(6)]);
}

#[test]
fn an_incomplete_level_is_not_found() {
    assert_eq!(markers(&[("MAP01", &LEVEL[..3])]), []);
    assert_eq!(markers(&[("MAP01", &LEVEL[..3]), ("OTHER", &[])]), []);
    assert_eq!(markers(&[("MAP01", &["things", "LINEDEFS", "SIDEDEFS", "VERTEXES"])]), []);
}

#[test]
fn a_long_name_is_not_a_level() {
    assert_eq!(markers(&[("LEVEL1", &LEVEL)]), []);
}

#[test]
fn the_first_of_two_levels_with_the_same_name_is_used() {
    assert_eq!(markers(&[("MAP01", &LEVEL), ("map01", &LEVEL)]), [LumpId(0)]);
}

#[test]
fn gl_nodes_have_markers_too() {
    assert_eq!(markers(&[("MAP01", &LEVEL), ("GL_MAP01", &GL_NODES)]), [LumpId(0), LumpId(5)]);
}

#[test]
fn each_archive_has_its_own_levels() {
    let lumps: Vec<_> = ["E1M1"].iter().chain(&LEVEL).map(|name| (*name, "x")).collect();
    let service = service(&[(ArchiveKind::Main, &lumps), (ArchiveKind::AddOn, &lumps)]);
    // the archives with GL nodes are between them
    assert_eq!(service.archive_count(), 4);
    assert_eq!(service.level_markers(0), [LumpId(0)]);
    assert_eq!(service.level_markers(2), [LumpId(5)]);
}

/// The names of the WADs for which GL nodes were opened.
fn opened(archives: &[(ArchiveKind, &[(&str, &[&str])])]) -> Vec<String> {
    let lumps: Vec<(ArchiveKind, Vec<_>)> = archives
        .iter()
        .map(|(kind, groups)| {
            let names = groups.iter().flat_map(|(m, parts)| [*m].into_iter().chain(parts.to_vec()));
            (*kind, names.map(|name| (name, "x")).collect())
        })
        .collect();
    let lumps: Vec<_> = lumps.iter().map(|(kind, lumps)| (*kind, &lumps[..])).collect();
    let nodes = FakeGlNodes::default();
    service_with_nodes(&lumps, &nodes).unwrap();
    nodes.opened.take().iter().map(|path| path.display().to_string()).collect()
}

#[test]
fn gl_nodes_are_opened_for_wads_with_levels() {
    assert_eq!(
        opened(&[
            (ArchiveKind::Main, &[("MAP01", &LEVEL)]),
            (ArchiveKind::AddOn, &[("NOLEVEL", &[])]),
            (ArchiveKind::AddOn, &[("MAP01", &LEVEL)]),
        ]),
        ["0.wad", "2.wad"]
    );
}

#[test]
fn internal_gl_nodes_must_cover_every_level() {
    let complete: &[(&str, &[&str])] = &[("MAP01", &LEVEL), ("GL_MAP01", &GL_NODES)];
    assert!(opened(&[(ArchiveKind::AddOn, complete)]).is_empty());

    let one_missing: &[(&str, &[&str])] =
        &[("MAP01", &LEVEL), ("GL_MAP01", &GL_NODES), ("MAP02", &LEVEL)];
    assert_eq!(opened(&[(ArchiveKind::AddOn, one_missing)]), ["0.wad"]);

    let too_early: &[(&str, &[&str])] = &[("GL_MAP01", &GL_NODES), ("MAP01", &LEVEL)];
    assert_eq!(opened(&[(ArchiveKind::AddOn, too_early)]), ["0.wad"]);
}

#[test]
fn gl_nodes_come_straight_after_their_wad() {
    let nodes = FakeGlNodes { lumps: &[("GL_E1M1", "nodes"), ("A", "gwa")], ..Default::default() };
    let level: Vec<_> = ["E1M1"].iter().chain(&LEVEL).map(|name| (*name, "x")).collect();
    let service = service_with_nodes(
        &[(ArchiveKind::Main, &level), (ArchiveKind::AddOn, &[("A", "add-on")])],
        &nodes,
    )
    .unwrap();
    assert_eq!(service.find(name("GL_E1M1")), Some(LumpId(5)));
    assert_eq!(service.lumps()[5].archive, 1);
    assert_eq!(service.find(name("A")), Some(LumpId(7)));
}
