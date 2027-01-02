//! Unit tests for `src/service/line_reader.rs`.

use edge_core::domain::RadScriptAction;
use edge_parse::domain::Strictness;

use crate::common::{error, parse, trigger};

#[test]
fn a_backslash_joins_lines() {
    let states = trigger("WAIT_UNTIL_DEAD a \\\n  b\nWAIT \\\r\n 1T\nSLEEP").states;
    let monsters = vec!["a".to_owned(), "b".to_owned()];
    assert_eq!(states[0].action, Some(RadScriptAction::WaitUntilDead { tag: 0, monsters }));
    assert_eq!((&states[1].action, states[1].tics), (&Some(RadScriptAction::Sleep), 1));
}

#[test]
fn a_mistake_is_in_the_line_where_its_command_starts() {
    let error = parse("START_MAP A \\\n\nFOO \\\n 1", Strictness::Strict).unwrap_err();
    assert!(error.contains("near line 3 of"), "{error}");
}

#[test]
fn carriage_returns_are_ignored() {
    assert!(parse("START_MAP A\r\nEND_MAP\r\n", Strictness::Strict).is_ok());
}

#[test]
fn long_lines_are_refused() {
    let line = |length: usize| format!("\n;{}", "x".repeat(length - 1));
    assert!(parse(&line(2046), Strictness::Strict).is_ok());
    assert_eq!(error(&line(2047)), "RTS script: line 2 too long !!");
}
