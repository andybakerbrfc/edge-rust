//! Unit tests for `src/domain/scanner.rs`.

use edge_parse::domain::Scanner;

#[test]
fn floats_are_read_up_to_the_first_mistake() {
    let pair = |text| {
        let mut scanner = Scanner::new(text);
        (scanner.float(), scanner.character(':').float())
    };
    assert_eq!(pair("20:100"), (Some(20.0), Some(100.0)));
    assert_eq!(pair(" 0x1p3 : 1e1"), (Some(8.0), Some(10.0)));
    assert_eq!(pair("20,100"), (Some(20.0), None));
    assert_eq!(pair("x:100"), (None, None));
    assert_eq!(pair("INFINITY:nan(1)").0, Some(f32::INFINITY));
    assert!(pair("INFINITY:nan(1)").1.unwrap().is_nan());
}

#[test]
fn integers_have_several_bases() {
    let mut scanner = Scanner::new("0x1F,-010,09");
    assert_eq!(scanner.integer(), Some(31));
    assert_eq!(scanner.character(',').integer(), Some(-8));
    // the 9 is not an octal digit
    assert_eq!(scanner.character(',').integer(), Some(0));
    assert!(scanner.is_ok());
    assert_eq!(scanner.character(',').integer(), None);
    assert!(!scanner.is_ok());

    assert_eq!(Scanner::new("010").decimal(), Some(10));
    assert_eq!(Scanner::new("0x1F").decimal(), Some(0));
    assert_eq!(Scanner::new("0x").integer(), None);
}

#[test]
fn hexadecimal_numbers_have_a_width() {
    let mut scanner = Scanner::new("#FF08+5Z");
    let scanner = scanner.character('#');
    assert_eq!(scanner.hexadecimal(2), Some(0xFF));
    assert_eq!(scanner.hexadecimal(2), Some(8));
    assert_eq!(scanner.hexadecimal(2), Some(5));
    assert_eq!(scanner.hexadecimal(2), None);
    assert_eq!(Scanner::new("0x5").hexadecimal(2), None);
}

#[test]
fn white_space_is_skipped_except_before_exact_characters() {
    assert!(Scanner::new("  :").character(':').is_ok());
    assert!(!Scanner::new("  :").exact_character(':').is_ok());
}
