//! Text handling which behaves exactly like the C library functions used by
//! the original code.  Text is kept as bytes, since command lines and file
//! names need not be valid UTF-8.

use std::ffi::CString;

/// Same as C `isspace` in the default locale.
pub fn is_space(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | 0x0b | 0x0c | b'\r')
}

/// Same as C `atoi`: ignores leading spaces and anything after the number,
/// and gives 0 when there is no number.
pub fn atoi(text: &[u8]) -> i32 {
    let mut rest = text;
    while let [first, tail @ ..] = rest
        && is_space(*first)
    {
        rest = tail;
    }
    let negative = matches!(rest, [b'-', ..]);
    if let [b'-' | b'+', tail @ ..] = rest {
        rest = tail;
    }
    let mut value: i64 = 0;
    for digit in rest.iter().take_while(|c| c.is_ascii_digit()) {
        let digit = i64::from(digit - b'0');
        value = value.saturating_mul(10);
        value = if negative {
            value.saturating_sub(digit)
        } else {
            value.saturating_add(digit)
        };
    }
    // glibc parses a long and then drops the upper half
    value as i32
}

/// Makes a C string, which ends at the first NUL byte if there is one.
pub fn to_c(text: &[u8]) -> CString {
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    CString::new(&text[..end]).expect("NUL bytes were removed")
}

/// For showing text in messages.
pub fn show(text: &[u8]) -> String {
    String::from_utf8_lossy(text).into_owned()
}
