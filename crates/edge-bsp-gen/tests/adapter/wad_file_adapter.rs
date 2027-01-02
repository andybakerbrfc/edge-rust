//! Unit tests for `src/adapter/wad_file_adapter.rs`.

use edge_bsp_gen::adapter::WadFileAdapter;
use edge_bsp_gen::port::InboundWadPort;

#[test]
fn reads_from_any_position() {
    let path = crate::temporary_file("read.wad");
    std::fs::write(&path, b"0123456789").unwrap();
    let wad = WadFileAdapter::open(&path).unwrap();
    assert_eq!(wad.name(), path.display().to_string());

    let mut buffer = [0; 4];
    assert_eq!(wad.read_at(5, &mut buffer).unwrap(), 4);
    assert_eq!(&buffer, b"5678");
    assert_eq!(wad.read_at(0, &mut buffer).unwrap(), 4);
    assert_eq!(&buffer, b"0123");
}

#[test]
fn returns_less_at_the_end() {
    let path = crate::temporary_file("end.wad");
    std::fs::write(&path, b"0123456789").unwrap();
    let wad = WadFileAdapter::open(&path).unwrap();
    let mut buffer = [0; 4];
    assert_eq!(wad.read_at(8, &mut buffer).unwrap(), 2);
    assert_eq!(&buffer[..2], b"89");
    assert_eq!(wad.read_at(1000, &mut buffer).unwrap(), 0);
}

#[test]
fn reports_a_missing_file() {
    assert!(WadFileAdapter::open(&crate::temporary_file("missing.wad")).is_err());
}
