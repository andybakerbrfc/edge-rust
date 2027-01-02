//! Unit tests for `src/adapter/single_lump_adapter.rs`.

use edge_lump::adapter::SingleLumpAdapter;
use edge_lump::domain::LumpError;
use edge_lump::port::InboundArchivePort;

use crate::common::{TempFile, name};

#[test]
fn a_file_can_be_a_single_lump() {
    let file = TempFile::new("single.lmp", b"demo");
    let archive = SingleLumpAdapter::open(&file.0, name("demo1")).unwrap();

    assert_eq!(archive.entries().len(), 1);
    assert_eq!(&archive.entries()[0].raw_name, b"DEMO1\0\0\0");
    assert_eq!(*archive.read(0).unwrap(), *b"demo");
    assert_eq!(*archive.read(0).unwrap(), *b"demo");
    assert!(matches!(archive.read(1), Err(LumpError::NoSuchLump)));
}
