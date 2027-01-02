//! Unit tests for `src/demo_options.rs`.

mod common;

use common::args;
use edge::demo_options::DemoOptions;
use edge_demo::domain::DemoFormat;

fn error(list: &[&str]) -> String {
    DemoOptions::from_args(&args(list)).unwrap_err()
}

#[test]
fn recording_is_optional() {
    assert_eq!(DemoOptions::from_args(&args(&["-warp", "E1M1"])), Ok(None));
    // the options of the gameplay tests
    let list = ["-warp", "E1M1", "-record-state", "x", "-record-tics", "9"];
    assert_eq!(DemoOptions::from_args(&args(&list)), Ok(None));
}

#[test]
fn file_and_format() {
    for (name, format) in [
        ("text", DemoFormat::Text),
        ("binary", DemoFormat::Binary),
        ("TEXT", DemoFormat::Text),
    ] {
        let list = ["-record", "a/b.dem", "-warp", "E1M1", "-record-format", name];
        let options = DemoOptions::from_args(&args(&list)).unwrap().unwrap();
        assert_eq!(options, DemoOptions::Record { file: "a/b.dem".into(), format });
    }
}

#[test]
fn file_level_and_format_are_required() {
    let format = ["-record-format", "text"];
    let with = |list: &[&str]| error(&[list, &format[..]].concat());
    assert!(with(&["-warp", "1", "-record"]).contains("name of the file"));
    assert!(with(&["-record", "x"]).contains("-warp"));
    assert!(with(&["-record", "x", "-warp"]).contains("-warp"));
    assert!(with(&["-record", "x", "-warp", ""]).contains("-warp"));
    assert!(error(&["-record", "x", "-warp", "1"]).contains("-record-format"));
    assert!(error(&["-record", "x", "-warp", "1", "-record-format"]).contains("-record-format"));
}

#[test]
fn contradictions_are_errors() {
    let list = ["-record", "x", "-warp", "1", "-record-format", "lmp"];
    assert!(error(&list).contains("unknown demo format 'lmp'"));
    let list = ["-record", "x", "-warp", "1", "-record-format", "text", "-loadgame", "1"];
    assert!(error(&list).contains("-loadgame"));
    assert!(error(&["-record-format", "text"]).contains("-record <file>"));
}

#[test]
fn playing_needs_only_the_file() {
    let options = DemoOptions::from_args(&args(&["-playdemo", "a.dem", "-singletics"]));
    assert_eq!(options, Ok(Some(DemoOptions::Play { file: "a.dem".into() })));
    assert!(error(&["-playdemo"]).contains("file is missing"));
    assert!(error(&["-playdemo", "-singletics"]).contains("file is missing"));
    assert!(error(&["-playdemo", "x", "-record", "y"]).contains("exclude each other"));
    assert!(error(&["-timedemo", "x"]).contains("-playdemo"));
}
