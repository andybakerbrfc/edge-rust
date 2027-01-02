//! Unit tests for `src/service/caching_lump_service.rs`.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use edge_lump::domain::{ArchiveEntry, ArchiveKind, LumpData, LumpError, LumpId, LumpList};
use edge_lump::port::InboundArchivePort;
use edge_lump::service::{CachingLumpService, IndexedLumpService, LumpService};

use crate::common::{FakeGlNodes, name, service};

/// Three lumps.  Counts the reads, and the first one of the last lump fails.
struct CountingArchive {
    entries: Vec<ArchiveEntry>,
    reads: Arc<AtomicUsize>,
}

impl InboundArchivePort for CountingArchive {
    fn path(&self) -> &Path {
        Path::new("counting.wad")
    }

    fn entries(&self) -> &[ArchiveEntry] {
        &self.entries
    }

    fn read(&self, index: usize) -> Result<LumpData, LumpError> {
        let earlier = self.reads.fetch_add(1, Ordering::Relaxed);
        if index == 2 && earlier == 0 {
            Err(LumpError::OutsideFile)
        } else {
            Ok(LumpData::from(&[index as u8][..]))
        }
    }
}

fn counting_service(limit: usize) -> (CachingLumpService<IndexedLumpService>, Arc<AtomicUsize>) {
    let reads = Arc::new(AtomicUsize::new(0));
    let entries = [b'A', b'B', b'C'];
    let entries = entries.map(|c| ArchiveEntry {
        raw_name: [c, 0, 0, 0, 0, 0, 0, 0],
        size: 1,
    });
    let archive = CountingArchive {
        entries: entries.into(),
        reads: reads.clone(),
    };
    let archives: Vec<(_, Box<dyn InboundArchivePort>)> =
        vec![(ArchiveKind::Main, Box::new(archive))];
    let lumps = IndexedLumpService::new(archives, &FakeGlNodes::default()).unwrap();
    (CachingLumpService::new(lumps, limit), reads)
}

#[test]
fn a_lump_in_use_is_shared() {
    let (lumps, reads) = counting_service(0);
    let first = lumps.read(LumpId(0)).unwrap();
    let second = lumps.read(LumpId(0)).unwrap();
    assert_eq!(first.as_ptr(), second.as_ptr());
    assert_eq!(reads.load(Ordering::Relaxed), 1);

    // one user is enough to keep it
    drop(first);
    assert_eq!(lumps.read(LumpId(0)).unwrap().as_ptr(), second.as_ptr());
    assert_eq!(reads.load(Ordering::Relaxed), 1);
}

#[test]
fn a_released_lump_stays_within_the_limit() {
    let (lumps, reads) = counting_service(1);
    drop(lumps.read(LumpId(0)).unwrap());
    assert!(lumps.is_cached(LumpId(0)));
    assert_eq!(*lumps.read(LumpId(0)).unwrap(), [0]);
    assert_eq!(reads.load(Ordering::Relaxed), 1);

    // the next one needs its place
    assert_eq!(*lumps.read(LumpId(1)).unwrap(), [1]);
    assert!(!lumps.is_cached(LumpId(0)));
    assert_eq!(*lumps.read(LumpId(0)).unwrap(), [0]);
    assert_eq!(reads.load(Ordering::Relaxed), 3);
}

#[test]
fn the_lump_which_was_not_read_for_the_longest_time_is_freed() {
    let (lumps, _) = counting_service(2);
    for id in [0, 1, 0, 2] {
        // the first read of lump 2 would fail if it was the first of all
        lumps.read(LumpId(id)).unwrap();
    }
    assert_eq!(
        [0, 1, 2].map(|id| lumps.is_cached(LumpId(id))),
        [true, false, true]
    );
}

#[test]
fn a_lump_in_use_is_kept_beyond_the_limit() {
    let (lumps, reads) = counting_service(1);
    let used = lumps.read(LumpId(0)).unwrap();
    drop(lumps.read(LumpId(1)).unwrap());
    lumps.read(LumpId(2)).unwrap();
    assert!(!lumps.is_cached(LumpId(1)));
    assert_eq!(lumps.read(LumpId(0)).unwrap().as_ptr(), used.as_ptr());
    assert_eq!(reads.load(Ordering::Relaxed), 3);
}

#[test]
fn different_lumps_are_not_shared() {
    let (lumps, _) = counting_service(0);
    let (a, b) = (
        lumps.read(LumpId(0)).unwrap(),
        lumps.read(LumpId(1)).unwrap(),
    );
    assert_eq!((&*a, &*b), (&[0][..], &[1][..]));
}

#[test]
fn a_failed_read_is_not_remembered() {
    let (lumps, _) = counting_service(0);
    assert!(matches!(lumps.read(LumpId(2)), Err(LumpError::OutsideFile)));
    assert_eq!(*lumps.read(LumpId(2)).unwrap(), [2]);
}

#[test]
fn everything_else_is_passed_on() {
    let lumps = CachingLumpService::new(
        service(&[(
            ArchiveKind::AddOn,
            &[
                ("F_START", ""),
                ("A", "a"),
                ("B", "b"),
                ("F_END", ""),
                ("PLAYPAL", "p"),
                ("C", "c"),
            ],
        )]),
        0,
    );
    assert_eq!(lumps.lumps().len(), 6);
    assert_eq!(lumps.archive_count(), 1);
    assert_eq!(lumps.archive_path(0), Path::new("0.wad"));
    assert_eq!(lumps.archive_kind(0), ArchiveKind::AddOn);
    assert_eq!(lumps.find(name("A")), Some(LumpId(1)));
    assert_eq!(lumps.find_graphic(name("A")), None);
    assert_eq!(lumps.find_patch(name("C")), Some(LumpId(5)));
    assert_eq!(lumps.list(0, LumpList::Flats), [LumpId(1), LumpId(2)]);
    assert_eq!(
        lumps
            .find_flat_sequence(name("A"), name("B"))
            .unwrap()
            .len(),
        2
    );
    assert_eq!(lumps.texture_lumps(0).palette, Some(LumpId(4)));
    assert_eq!(lumps.palette_for(LumpId(1)), None);
    assert!(lumps.level_markers(0).is_empty());
}
