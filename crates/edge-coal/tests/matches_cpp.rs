//! Compares the results of scripts with those of the C++ version.
//!
//! The `.txt` files in `data` were written by a program which used the original C++ code.
//! They contain the error messages, and the calls of native functions with the parameters.

mod common;

use common::{compile, run, service, take_journal};

const NATIVES: &str = include_str!("data/natives.ec");

fn assert_same(scripts: &[&str], functions: &str, expected: &str) {
    let mut service = service();
    for script in scripts {
        compile(&mut service, script);
    }
    for function in functions.split_whitespace() {
        run(&mut service, function);
    }

    let journal = take_journal();
    for (i, (line, expected)) in journal.lines().zip(expected.lines()).enumerate() {
        assert_eq!(line, expected, "line {}", i + 1);
    }
    assert_eq!(journal, expected);
}

#[test]
fn operators_and_statements() {
    assert_same(
        &[NATIVES, include_str!("data/language.ec")],
        "numbers conditions vectors texts not_a_number loops nested pass zero endless deeper \
         asserted parameter outer kept_values texts",
        include_str!("data/language.txt"),
    );
}

#[test]
fn mistakes() {
    assert_same(
        &[NATIVES, include_str!("data/mistakes.ec")],
        "last",
        include_str!("data/mistakes.txt"),
    );
}

/// The test script of the C++ version.
#[test]
fn test_script_of_coal() {
    assert_same(&[include_str!("data/test.ec")], "main", include_str!("data/test.txt"));
}

/// The scripts of the game.  When they change on purpose, `data/status_bar.txt` must change
/// as well.
#[test]
fn status_bar() {
    assert_same(
        &[
            include_str!("../../../data/doom/coal_api.ec"),
            include_str!("../../../data/doom/coal_hud.ec"),
        ],
        "begin_level draw_all draw_all draw_all draw_all",
        include_str!("data/status_bar.txt"),
    );
}
