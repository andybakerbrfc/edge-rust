//! Unit tests for `src/service/tokens.rs`.

use crate::common::{error, words};

#[test]
fn texts_and_expressions_are_one_parameter() {
    assert_eq!(words("\"a b;c//d\" (x (y z)) e"), ["\"a b;c//d\"", "(x (y z))", "e"]);
}

#[test]
fn text_and_brackets_end_a_parameter() {
    assert_eq!(words("\"a\"b (c)d"), ["\"a\"", "b", "(c)", "d"]);
}

#[test]
fn comments_end_the_line() {
    assert_eq!(words("a;b"), ["a"]);
    assert_eq!(words("a//b"), ["a"]);
    assert_eq!(words("a/b"), ["a/b"]);
}

#[test]
fn mistakes_are_found() {
    for (line, expected) in [
        ("\"a", "Nonterminated string found."),
        ("(a", "Nonterminated expression found."),
        ("(\")\"a)", "Nonterminated string found."),
        ("a )", "Unmatched ')' bracket found"),
        ("1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17", "Too many tokens on line"),
    ] {
        assert_eq!(error(line), expected, "{line}");
    }
}
