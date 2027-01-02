/// `isspace` in C.  `is_ascii_whitespace` lacks the vertical tab.
pub fn is_space(c: u8) -> bool {
    c.is_ascii_whitespace() || c == 0x0b
}

pub fn starts_with_ignore_case(text: &[u8], start: &[u8]) -> bool {
    text.len() >= start.len() && text[..start.len()].eq_ignore_ascii_case(start)
}

/// C strings end at the first zero.
pub fn until_zero(text: &[u8]) -> &[u8] {
    text.split(|&c| c == 0).next().unwrap_or(text)
}
