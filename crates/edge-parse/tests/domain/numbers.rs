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

/// The expected results are those of `sscanf` in glibc.
#[test]
fn floats_can_be_hexadecimal() {
    for (text, expected) in [
        ("0x1F", 31.0),
        ("-0X1f", -31.0),
        ("0x.8", 0.5),
        ("0x1.8P3T", 12.0),
        ("0x1P-1", 0.5),
        ("0x1E+5", 30.0),
        ("0x1..2", 1.0),
        ("0x1P99999999999999999999", f32::INFINITY),
        ("0x1P-99999999999999999999", 0.0),
    ] {
        assert_eq!(leading_float(text), Some(expected), "{text}");
    }
    for text in ["0x", "0xG", "0x.", "0xP1", "0x1P", "0x1P+"] {
        assert_eq!(leading_float(text), None, "{text}");
    }
}

/// The expected results are those of `sscanf` in glibc.
#[test]
fn floats_can_be_infinite_or_not_a_number() {
    for text in ["INF", "inf", "+INF", "INFINITY", "INFX", "INFINITYX"] {
        assert_eq!(leading_float(text), Some(f32::INFINITY), "{text}");
    }
    assert_eq!(leading_float("-INF"), Some(f32::NEG_INFINITY));
    for text in ["NAN", "nan", "-NAN", "NANX", "NAN()", "NAN(A_1)X"] {
        assert!(leading_float(text).is_some_and(f32::is_nan), "{text}");
    }
    for text in ["I", "IN", "INFI", "INFINIT", "N", "NA", "NAN(", "NAN(A", "NAN(-)"] {
        assert_eq!(leading_float(text), None, "{text}");
    }
}

#[test]
fn hexadecimal_floats_are_rounded_once() {
    // half way between two numbers: to the even one, unless there is any more
    assert_eq!(leading_float("0x1000001"), Some(16777216.0));
    assert_eq!(leading_float("0x1000001.00000000000000000001"), Some(16777218.0));
    // the smallest number, and half of it
    assert_eq!(leading_float("0x1P-149"), Some(f32::from_bits(1)));
    assert_eq!(leading_float("0x1P-150"), Some(0.0));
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
