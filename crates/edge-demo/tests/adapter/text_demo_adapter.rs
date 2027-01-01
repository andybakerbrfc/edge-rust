//! Unit tests for `src/adapter/text_demo_adapter.rs`.

use edge_demo::adapter::TextDemoAdapter;
use edge_demo::domain::Demo;
use edge_demo::port::{InboundDemoPort, OutboundDemoPort};

use crate::common;

const TEXT: &str = "\
edge-demo 1
engine 1.35.0
file DOOM.WAD
file my  maps é.wad
level E1M1
skill 4
deathmatch 0
seed -12345
player 0 human
player 3 bot
option nomonsters 1
option menu_grav -8
tics
1 255 0123456789abcdef | 0 -128 127 -1 -32768 32767 255 128 | 3 0 0 0 0 0 0 0
2 0 ffffffffffffffff
end level-exited
";

fn read(text: &str) -> Result<Demo, String> {
    TextDemoAdapter::new(text.as_bytes()).read().map_err(|e| e.to_string())
}

#[test]
fn writes_the_documented_format() {
    let mut data = Vec::new();
    common::write(&mut TextDemoAdapter::new(&mut data), &common::demo(true));
    assert_eq!(String::from_utf8(data).unwrap(), TEXT);
}

#[test]
fn reads_what_it_writes() {
    assert_eq!(read(TEXT), Ok(common::demo(true)));
}

#[test]
fn a_recording_can_stop_after_any_tic() {
    let text = TEXT.strip_suffix("end level-exited\n").unwrap();
    assert_eq!(read(text), Ok(common::demo(false)));
}

#[test]
fn names_cannot_add_lines() {
    let mut demo = common::demo(true);
    demo.header.files[1] = "a\nlevel E9M9".to_owned();
    let mut data = Vec::new();
    TextDemoAdapter::new(&mut data).write_header(&demo.header).unwrap();
    let header = read(std::str::from_utf8(&data).unwrap()).unwrap().header;
    assert_eq!((header.files[1].as_str(), header.level.as_str()), ("a?level E9M9", "E1M1"));
}

#[test]
fn mistakes_are_reported_with_their_line() {
    for (from, to, message) in [
        ("edge-demo 1", "edge-demo 2", "line 1: expected 'edge-demo 1'"),
        ("skill 4", "skill x", "line 6: wrong value 'x'"),
        ("skill 4", "skill", "line 6: a value is missing"),
        ("skill 4", "skill 4 5", "line 6: unexpected '5'"),
        ("skill 4", "colour 4", "line 6: unknown entry 'colour'"),
        ("skill 4\n", "", "line 12: the header has no skill"),
        ("0 human", "0 monster", "line 9: unknown kind of player 'monster'"),
        ("tics\n1", "1", "line 13: unknown entry '1'"),
        ("2 0 ff", "3 0 ff", "line 15: expected tic 2, not 3"),
        ("2 0 ff", "2 0 xf", "line 15: wrong checksum 'xfffffffffffffff'"),
        ("0 -128", "0 -129", "line 14: wrong value '-129'"),
        ("255 128", "255", "line 14: a value is missing"),
        ("exited\n", "exited\n3 0 0\n", "line 17: text after the end"),
    ] {
        assert!(TEXT.contains(from));
        assert_eq!(read(&TEXT.replacen(from, to, 1)), Err(message.to_owned()), "{to}");
    }
    assert_eq!(read(""), Err("line 1: expected 'edge-demo 1'".to_owned()));
    assert_eq!(
        read("edge-demo 1\nskill 4\n"),
        Err("line 2: the header is incomplete".to_owned())
    );
}
