//! Unit tests for `src/domain/numbers.rs`.

use edge_parse::domain::{leading_float, leading_integer};

#[test]
fn a_float_ends_at_the_first_other_character() {
    for (text, expected) in
        [("1.5T", 1.5), (" -2", -2.0), (".5", 0.5), ("3.", 3.0), ("1E2X", 100.0), ("+4,", 4.0)]
    {
        assert_eq!(leading_float(text), Some(expected), "{text}");
    }
    for text in ["", "X", ".", "-", "1E", "1E+"] {
        assert_eq!(leading_float(text), None, "{text}");
    }
}

#[test]
fn an_integer_ends_at_the_first_other_character() {
    for (text, expected) in [("12T", 12), (" -3", -3), ("+4", 4), ("X", 0), ("", 0), ("08", 8)] {
        assert_eq!(leading_integer(text, 10), expected, "{text}");
    }
}

#[test]
fn base_0_accepts_hexadecimal_and_octal_numbers() {
    for (text, expected) in [("0x1F", 31), ("010", 8), ("08", 0), ("0XG", 0), ("10", 10)] {
        assert_eq!(leading_integer(text, 0), expected, "{text}");
    }
}

#[test]
fn large_integers_are_cut_off_like_in_cpp() {
    assert_eq!(leading_integer("4294967297", 10), 1);
    assert_eq!(leading_integer("99999999999999999999", 10), -1);
    assert_eq!(leading_integer("-99999999999999999999", 10), 0);
}
