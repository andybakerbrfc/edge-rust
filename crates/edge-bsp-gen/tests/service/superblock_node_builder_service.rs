//! Unit tests for `src/service/superblock_node_builder_service.rs`, and the private
//! modules it uses.

use edge_bsp_gen::domain::NodeBuildError;
use edge_bsp_gen::service::{NodeBuilderService, SuperblockNodeBuilderService};

use crate::common::{
    FixedClock, MemoryGwa, MemoryWad, RecordedProgress, TestLevel, build, lumps_of, random_level,
    wad,
};

const SQUARE: [(i16, i16); 4] = [(0, 0), (0, 256), (256, 256), (256, 0)];

/// An L-shaped room, which needs one node.
fn l_shape() -> TestLevel {
    TestLevel::room(&[(0, 0), (0, 256), (128, 256), (128, 128), (256, 128), (256, 0)])
}

fn lump(gwa: &[u8], name: &str) -> Vec<u8> {
    lumps_of(gwa).into_iter().find(|(n, _)| n == name).unwrap().1
}

fn u16s(data: &[u8]) -> Vec<u16> {
    data.chunks_exact(2).map(|raw| u16::from_le_bytes([raw[0], raw[1]])).collect()
}

fn reason(level: &TestLevel) -> String {
    build(level.wad()).unwrap_err().to_string()
}

#[test]
fn a_convex_room_is_one_subsector() {
    let gwa = build(TestLevel::room(&SQUARE).wad()).unwrap();
    assert_eq!(lump(&gwa, "GL_VERT"), b"gNd2");
    assert_eq!(u16s(&lump(&gwa, "GL_SSECT")), [4, 0]);
    assert!(lump(&gwa, "GL_NODES").is_empty());
    // clockwise: each seg starts where the last one ended
    let segs = u16s(&lump(&gwa, "GL_SEGS"));
    let segs: Vec<&[u16]> = segs.chunks_exact(5).collect();
    assert_eq!(segs.len(), 4);
    for (i, seg) in segs.iter().enumerate() {
        assert_eq!(seg[1], segs[(i + 1) % 4][0]);
        // on the right side, without partner
        assert_eq!(seg[3..], [0, 0xFFFF]);
    }
}

#[test]
fn lumps_are_in_the_order_of_the_specification() {
    let names: Vec<String> = lumps_of(&build(l_shape().wad()).unwrap())
        .into_iter()
        .map(|(name, _)| name)
        .collect();
    assert_eq!(names, ["GL_MAP01", "GL_VERT", "GL_SEGS", "GL_SSECT", "GL_NODES", "GL_PVS"]);
}

#[test]
fn a_concave_room_is_divided() {
    let gwa = build(l_shape().wad()).unwrap();
    assert_eq!(lump(&gwa, "GL_SSECT").len(), 2 * 4);
    let node = u16s(&lump(&gwa, "GL_NODES"));
    assert_eq!(node.len(), 14);
    // both children are subsectors
    assert!(node[12] & 0x8000 != 0 && node[13] & 0x8000 != 0);

    // the two minisegs are partners of each other, and belong to no line
    let segs = u16s(&lump(&gwa, "GL_SEGS"));
    let segs: Vec<&[u16]> = segs.chunks_exact(5).collect();
    let minisegs: Vec<usize> = (0..segs.len()).filter(|&i| segs[i][2] == 0xFFFF).collect();
    assert_eq!(minisegs.len(), 2);
    assert_eq!(usize::from(segs[minisegs[0]][4]), minisegs[1]);
    assert_eq!(usize::from(segs[minisegs[1]][4]), minisegs[0]);
}

#[test]
fn the_marker_contains_keywords() {
    let gwa = build(TestLevel::room(&SQUARE).wad()).unwrap();
    let marker = String::from_utf8(lump(&gwa, "GL_MAP01")).unwrap();
    let lines: Vec<&str> = marker.lines().collect();
    assert_eq!(lines[..3], [
        "BUILDER=glBSP 2.27",
        "OPTIONS=-v2 -factor 11 -f",
        "TIME=2027-01-02 03:04:05.0000",
    ]);
    assert!(lines[3].starts_with("CHECKSUM=0x"));
    assert_eq!(lines.len(), 4);
}

#[test]
fn without_a_clock_there_is_no_time() {
    let clock = Box::new(FixedClock(None));
    let service = SuperblockNodeBuilderService::new(clock, Box::<RecordedProgress>::default());
    let gwa = MemoryGwa::default();
    service.build(&MemoryWad(TestLevel::room(&SQUARE).wad()), &gwa).unwrap();
    let marker = lump(&gwa.0.take().unwrap(), "GL_MAP01");
    assert!(!String::from_utf8(marker).unwrap().contains("TIME"));
}

#[test]
fn a_long_level_name_is_a_keyword() {
    let gwa = build(wad(&TestLevel::room(&SQUARE).lumps("MAP100"))).unwrap();
    let marker = lump(&gwa, "GL_LEVEL");
    assert!(marker.starts_with(b"LEVEL=MAP100\nBUILDER="));
}

#[test]
fn old_gl_nodes_and_other_lumps_are_left_out() {
    let mut lumps = vec![("PLAYPAL", vec![1, 2, 3])];
    let mut level = TestLevel::room(&SQUARE).lumps("MAP01");
    level.insert(5, ("GL_MAP01", b"old".to_vec()));
    level.insert(6, ("GL_VERT", b"old".to_vec()));
    lumps.extend(level);
    lumps.push(("COLORMAP", vec![4]));
    let gwa = build(wad(&lumps)).unwrap();
    assert_eq!(gwa, build(TestLevel::room(&SQUARE).wad()).unwrap());
}

#[test]
fn all_levels_are_built() {
    let mut lumps = TestLevel::room(&SQUARE).lumps("E1M1");
    lumps.extend(l_shape().lumps("E1M2"));
    let gwa = build(wad(&lumps)).unwrap();
    let names: Vec<String> = lumps_of(&gwa).into_iter().map(|(name, _)| name).collect();
    assert_eq!(names.len(), 12);
    assert_eq!((names[0].as_str(), names[6].as_str()), ("GL_E1M1", "GL_E1M2"));
}

/// Bug 30 in docs/observed-bugs.md.
#[test]
fn a_level_which_is_found_twice_is_built_twice() {
    let mut lumps = TestLevel::room(&SQUARE).lumps("MAP01");
    lumps.extend(l_shape().lumps("MAP01"));
    let gwa = build(wad(&lumps)).unwrap();
    let markers = lumps_of(&gwa).into_iter().filter(|(name, _)| name == "GL_MAP01").count();
    assert_eq!(markers, 2);
}

#[test]
fn of_overlapping_lines_only_the_first_is_used() {
    let mut level = TestLevel::room(&SQUARE);
    let copy = level.lines[1];
    level.lines.push(copy);
    let gwa = build(level.wad()).unwrap();
    let segs = u16s(&lump(&gwa, "GL_SEGS"));
    let lines: Vec<u16> = segs.chunks_exact(5).map(|seg| seg[2]).collect();
    assert_eq!(lines.len(), 4);
    assert!(lines.contains(&1) && !lines.contains(&4));
}

#[test]
fn hexen_lines_have_another_format() {
    let mut level = l_shape();
    let doom = build(level.wad()).unwrap();
    level.hexen = true;
    let hexen = build(level.wad()).unwrap();
    for name in ["GL_VERT", "GL_SEGS", "GL_SSECT", "GL_NODES"] {
        assert_eq!(lump(&doom, name), lump(&hexen, name));
    }
}

#[test]
fn things_are_not_required() {
    let mut level = TestLevel::room(&SQUARE);
    level.things.clear();
    assert!(build(level.wad()).is_ok());
}

#[test]
fn damaged_levels_are_errors() {
    let square = TestLevel::room(&SQUARE);

    let level = TestLevel { vertices: vec![], ..square.clone() };
    assert_eq!(reason(&level), "MAP01: Couldn't find any Vertices");
    let level = TestLevel { sector_tags: vec![], ..square.clone() };
    assert_eq!(reason(&level), "MAP01: Couldn't find any Sectors");
    let level = TestLevel { sides: vec![], ..square.clone() };
    assert_eq!(reason(&level), "MAP01: Couldn't find any Sidedefs");
    let level = TestLevel { lines: vec![], ..square.clone() };
    assert_eq!(reason(&level), "MAP01: Couldn't find any Linedefs");

    let mut level = square.clone();
    level.lines[2].end = 4;
    assert_eq!(reason(&level), "MAP01: No such vertex number #4");
    let mut level = square.clone();
    level.sides[2] = 1;
    assert_eq!(reason(&level), "MAP01: No such sector number #1");
    let mut level = square.clone();
    level.lines[2].right = 4;
    assert_eq!(reason(&level), "MAP01: No such sidedef number #4");
}

#[test]
fn a_level_without_usable_lines_is_an_error() {
    let mut level = TestLevel::room(&SQUARE);
    for line in &mut level.lines {
        line.end = line.start;
    }
    let error = build(level.wad()).unwrap_err();
    assert!(matches!(error, NodeBuildError::Internal { .. }), "{error}");
}

#[test]
fn damaged_files_are_errors() {
    assert!(matches!(build(vec![]), Err(NodeBuildError::NotAWad)));
    assert!(matches!(build(b"PACK\0\0\0\0\0\0\0\0".to_vec()), Err(NodeBuildError::NotAWad)));
    assert!(matches!(build(wad(&[])), Err(NodeBuildError::NoLevels)));
    assert!(matches!(build(wad(&[("PLAYPAL", vec![])])), Err(NodeBuildError::NoLevels)));
    let mut file = TestLevel::room(&SQUARE).wad();
    file.pop();
    assert!(matches!(build(file), Err(NodeBuildError::BadDirectory)));
}

#[test]
fn shows_the_progress() {
    let mut lumps = random_level(1).lumps("MAP01");
    lumps.extend(random_level(2).lumps("MAP02"));
    let progress = RecordedProgress::default();
    let clock = Box::new(FixedClock(None));
    let service = SuperblockNodeBuilderService::new(clock, Box::new(progress.clone()));
    service.build(&MemoryWad(wad(&lumps)), &MemoryGwa::default()).unwrap();

    assert_eq!(*progress.messages.borrow(), [
        "Reading: /wads/TEST.WAD",
        "TEST.WAD: Building GL nodes on MAP01\n",
        "TEST.WAD: Building GL nodes on MAP02\n",
        "Writing: TEST.gwa",
    ]);
    let percentages = progress.percentages.borrow();
    assert!(percentages.is_sorted());
    assert!(percentages.contains(&50));
    assert_eq!(percentages.last(), Some(&100));
}
