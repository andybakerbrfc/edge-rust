//! Unit tests for `src/adapter/wad_archive_adapter.rs`.

use edge_lump::adapter::WadArchiveAdapter;
use edge_lump::domain::LumpError;
use edge_lump::port::InboundArchivePort;

use crate::common::{TempFile, wad};

fn open_error(file: &TempFile) -> LumpError {
    WadArchiveAdapter::open(&file.0).err().expect("opening should fail")
}

#[test]
fn reads_the_directory_and_lumps_of_a_wad() {
    let file = TempFile::new("good.wad", &wad(&[("MAP01", b""), ("things", b"abc"), ("B", b"d")]));
    let archive = WadArchiveAdapter::open(&file.0).unwrap();

    let entries: Vec<_> = archive.entries().iter().map(|e| (&e.raw_name, e.size)).collect();
    assert_eq!(entries, [(b"MAP01\0\0\0", 0), (b"things\0\0", 3), (b"B\0\0\0\0\0\0\0", 1)]);
    assert_eq!(*archive.read(2).unwrap(), *b"d");
    assert_eq!(*archive.read(1).unwrap(), *b"abc");
    assert_eq!(*archive.read(0).unwrap(), *b"");
    assert!(matches!(archive.read(3), Err(LumpError::NoSuchLump)));
}

#[test]
fn refuses_other_files() {
    let text = TempFile::new("text.wad", b"This is not a WAD file.");
    assert!(matches!(open_error(&text), LumpError::NotAWad));
    let short = TempFile::new("short.wad", b"PWAD");
    assert!(matches!(open_error(&short), LumpError::NotAWad));
}

#[test]
fn reports_a_missing_file() {
    let result = WadArchiveAdapter::open("/no/such/file.wad".as_ref());
    assert!(matches!(result, Err(LumpError::Io(_))));
}

#[test]
fn refuses_a_directory_outside_the_file() {
    let mut contents = wad(&[("A", b"abc")]);
    contents.pop();
    let file = TempFile::new("cut.wad", &contents);
    assert!(matches!(open_error(&file), LumpError::BadDirectory));

    contents[4..8].fill(0xff);
    let file = TempFile::new("huge.wad", &contents);
    assert!(matches!(open_error(&file), LumpError::BadDirectory));
}

#[test]
fn a_damaged_lump_does_not_affect_the_others() {
    let mut contents = wad(&[("BAD", b"abc"), ("GOOD", b"def")]);
    // the size in the first directory entry
    contents[12 + 6 + 4..][..4].fill(0xff);
    let file = TempFile::new("bad-lump.wad", &contents);
    let archive = WadArchiveAdapter::open(&file.0).unwrap();

    assert!(matches!(archive.read(0), Err(LumpError::OutsideFile)));
    assert_eq!(*archive.read(1).unwrap(), *b"def");
}
