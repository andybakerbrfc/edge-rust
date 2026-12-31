//! Unit tests for `src/c_text.rs`.

use edge::c_text::{atoi, to_c};

#[test]
fn atoi_matches_the_c_library() {
    unsafe extern "C" {
        #[link_name = "atoi"]
        fn c_atoi(text: *const std::ffi::c_char) -> i32;
    }
    for text in [
        "", "0", "42", "-7", "+7", "  12", "\t\n\x0b 9", "12abc", "abc", "-", "+-3", "- 3",
        "3.9", "007", "2147483647", "2147483648", "-2147483649", "4294967297",
        "99999999999999999999", "-99999999999999999999",
    ] {
        let c = to_c(text.as_bytes());
        // SAFETY: c is a valid C string
        let expected = unsafe { c_atoi(c.as_ptr()) };
        assert_eq!(atoi(text.as_bytes()), expected, "{text:?}");
    }
}

#[test]
fn c_strings_end_at_nul() {
    assert_eq!(to_c(b"ab\0cd").to_bytes(), b"ab");
    assert_eq!(to_c(b"").to_bytes(), b"");
}
