//! Unit tests for `src/adapter/binary_demo_adapter.rs`.

use std::io::ErrorKind;

use edge_demo::adapter::BinaryDemoAdapter;
use edge_demo::domain::Demo;
use edge_demo::port::{InboundDemoPort, OutboundDemoPort};

use crate::common;

fn written(demo: &Demo) -> Vec<u8> {
    let mut data = Vec::new();
    common::write(&mut BinaryDemoAdapter::new(&mut data), demo);
    data
}

fn read(data: &[u8]) -> Result<Demo, ErrorKind> {
    BinaryDemoAdapter::new(data).read().map_err(|e| e.kind())
}

#[test]
fn writes_the_documented_format() {
    let data = written(&common::demo(true));
    assert!(data.starts_with(b"EDGEDEMO\x01\x00\x06\x001.35.0\x02\x00\x08\x00DOOM.WAD"));
    #[rustfmt::skip]
    let records = [
        1, 255, 0xef, 0xcd, 0xab, 0x89, 0x67, 0x45, 0x23, 0x01, 2,
        0, 0x80, 0x7f, 0xff, 0x00, 0x80, 0xff, 0x7f, 255, 128,
        3, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        1, 0, 255, 255, 255, 255, 255, 255, 255, 255, 0,
        2,
    ];
    assert!(data.ends_with(&records));
}

#[test]
fn reads_what_it_writes() {
    for demo in [common::demo(true), common::demo(false)] {
        assert_eq!(read(&written(&demo)), Ok(demo));
    }
}

#[test]
fn a_shortened_file_is_an_error_or_ends_after_a_tic() {
    let demo = common::demo(true);
    let data = written(&demo);
    let mut complete = 0;
    for length in 0..data.len() {
        if let Ok(shorter) = read(&data[..length]) {
            assert!(demo.tics.starts_with(&shorter.tics) && !shorter.level_exited);
            complete += 1;
        }
    }
    // after the header and after each of the two tics
    assert_eq!(complete, 3);
}

#[test]
fn rejects_other_data() {
    let mut data = written(&common::demo(true));
    data.push(2);
    assert_eq!(read(&data), Err(ErrorKind::InvalidData)); // something after the end
    data[8] = 9;
    assert_eq!(read(&data), Err(ErrorKind::InvalidData)); // version
    assert_eq!(read(b"edge-demo 1\n"), Err(ErrorKind::InvalidData));
}

#[test]
fn too_long_texts_are_an_error() {
    let mut header = common::header();
    header.level = "x".repeat(70_000);
    let result = BinaryDemoAdapter::new(Vec::new()).write_header(&header);
    assert_eq!(result.unwrap_err().kind(), ErrorKind::InvalidInput);
}
