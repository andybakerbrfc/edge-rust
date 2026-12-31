//! Unit tests for `src/service/line_reader.rs`.

use edge_parse::domain::Strictness;

use crate::common::{error, parse, trigger};

#[test]
fn a_backslash_joins_lines() {
    let commands = trigger("TIP \"a\" \\\n  5\nWAIT \\\r\n 1T\nSLEEP").commands;
    assert_eq!(commands[0].parameters, ["\"a\"", "5"]);
    assert_eq!(commands[1].parameters, ["1T"]);
    // the line where a command starts
    let lines: Vec<u32> = commands.iter().map(|command| command.line).collect();
    assert_eq!(lines, [3, 5, 7]);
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
