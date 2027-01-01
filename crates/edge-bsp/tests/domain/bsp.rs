//! Unit tests for `src/domain/bsp.rs`.

use std::sync::Arc;

use edge_bsp::domain::{Bsp, BspError, BspParts, NodeChild, Point};
use edge_core::domain::{LineId, SectorId, SubsectorId};

use crate::common::two_rooms;

#[test]
fn points_are_found_in_their_subsector() {
    let bsp = Bsp::new(&two_rooms()).unwrap();
    assert_eq!(bsp.root(), NodeChild::Node(0));
    assert_eq!(bsp.subsector_at(Point::new(10.0, 10.0)), SubsectorId(0));
    assert_eq!(bsp.subsector_at(Point::new(100.0, 10.0)), SubsectorId(1));
}

#[test]
fn a_level_can_have_no_nodes() {
    let mut parts = two_rooms();
    parts.nodes.clear();
    let bsp = Bsp::new(&parts).unwrap();
    assert_eq!(bsp.subsector_at(Point::new(100.0, 10.0)), SubsectorId(0));
}

#[test]
fn sectors_know_their_lines() {
    let bsp = Bsp::new(&two_rooms()).unwrap();
    let sector = bsp.sector(SectorId(1));
    assert_eq!(sector.lines, [0, 4, 5, 6].map(LineId));
    assert_eq!(sector.subsectors, [SubsectorId(1)]);
    assert_eq!(sector.middle, Point::new(96.0, 32.0));
}

#[test]
fn segs_know_both_sides() {
    let bsp = Bsp::new(&two_rooms()).unwrap();
    let seg = &bsp.segs_of(SubsectorId(0))[0];
    assert_eq!((seg.front, seg.back), (SubsectorId(0), Some(SubsectorId(1))));
    assert_eq!((seg.front_sector, seg.back_sector), (SectorId(0), Some(SectorId(1))));
    assert_eq!(seg.wall.unwrap().offset, 0.0);
    assert_eq!(bsp.segs_of(SubsectorId(0))[1].back_sector, None);
}

#[test]
fn a_room_without_ordinary_walls_shows_its_neighbour() {
    let mut parts = two_rooms();
    // the right room has only lines with the same sector on both sides
    for line in [0, 4, 5, 6] {
        parts.lines[line].front = SectorId(1);
        parts.lines[line].back = Some(SectorId(1));
    }
    let bsp = Bsp::new(&parts).unwrap();
    assert_eq!(bsp.subsector(SubsectorId(1)).deep_water, Some(SectorId(1)));
    assert_eq!(bsp.subsector(SubsectorId(0)).deep_water, None);
}

#[test]
fn damaged_levels_are_errors() {
    let error = |change: fn(&mut BspParts)| {
        let mut parts = two_rooms();
        change(&mut parts);
        Bsp::new(&parts).unwrap_err()
    };
    assert_eq!(error(|parts| parts.segs.clear()), BspError::NoSegs);
    assert_eq!(error(|parts| parts.subsectors.clear()), BspError::NoSubsectors);
    assert_eq!(error(|parts| parts.lines[2].ends[0] = 6), BspError::InvalidLine(2));
    assert_eq!(error(|parts| parts.segs[3].partner = Some(8)), BspError::InvalidSeg(3));
    assert_eq!(error(|parts| parts.segs[2].wall = Some((LineId(1), 1))), BspError::MissingSide(2));
    assert_eq!(error(|parts| parts.subsectors[1] = 4..7), BspError::UnusedSeg(7));
    assert_eq!(error(|parts| parts.subsectors[1] = 4..9), BspError::InvalidSubsector(1));
    let no_walls = error(|parts| parts.segs[4..].iter_mut().for_each(|seg| seg.wall = None));
    assert_eq!(no_walls, BspError::NoSector(1));
    let invalid = error(|parts| parts.nodes[0].children[1] = NodeChild::Node(1));
    assert_eq!(invalid, BspError::InvalidNode(0));
    let endless = error(|parts| parts.nodes[0].children[1] = NodeChild::Node(0));
    assert_eq!(endless, BspError::EndlessNode(0));
}

#[test]
fn several_threads_can_read_it() {
    let bsp = Arc::new(Bsp::new(&two_rooms()).unwrap());
    let other = Arc::clone(&bsp);
    let found = std::thread::spawn(move || other.subsector_at(Point::new(1.0, 1.0)));
    assert_eq!(found.join().unwrap(), bsp.subsector_at(Point::new(1.0, 1.0)));
}
