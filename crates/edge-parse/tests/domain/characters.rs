//! Unit tests for `src/domain/characters.rs`.

use edge_parse::domain::{is_space, starts_with_ignore_case, until_zero};

#[test]
fn spaces_are_the_same_as_in_c() {
    let spaces: Vec<u8> = (0..=255).filter(|&c| is_space(c)).collect();
    assert_eq!(spaces, b"\t\n\x0b\x0c\r ");
}

#[test]
fn a_start_is_found_in_any_case() {
    assert!(starts_with_ignore_case(b"#Define A", b"#DEFINE"));
    assert!(!starts_with_ignore_case(b"#DEF", b"#DEFINE"));
}

#[test]
fn text_ends_at_the_first_zero() {
    assert_eq!(until_zero(b"ab\0c\0"), b"ab");
    assert_eq!(until_zero(b"ab"), b"ab");
    assert_eq!(until_zero(b""), b"");
}
