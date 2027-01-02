//! Unit tests for `src/domain/lump_name.rs`.

use edge_lump::domain::LumpName;

use crate::common::name;

#[test]
fn names_are_in_upper_case() {
    assert_eq!(name("playpal"), name("PLAYPAL"));
    assert_eq!(name("e1m1").to_string(), "E1M1");
}

#[test]
fn names_have_up_to_eight_bytes() {
    assert_eq!(name("TEXTURE1").as_bytes(), b"TEXTURE1");
    assert_eq!(LumpName::new("TEXTURE10"), None);
}

#[test]
fn rubbish_after_the_first_zero_is_ignored() {
    assert_eq!(LumpName::from_raw(*b"MAP01\0xy"), name("MAP01"));
}
