use crate::domain::is_space;

fn skip_space(text: &str) -> &str {
    let spaces = text.bytes().take_while(|&c| is_space(c)).count();
    &text[spaces..]
}

/// The number at the start of a text, as `sscanf` with `%f` reads it.  Other
/// characters after it are ignored.
///
/// `sscanf` also accepts hexadecimal numbers, `INF` and `NAN`.  This does not.
pub fn leading_float(text: &str) -> Option<f32> {
    let text = skip_space(text);
    let digits = |text: &str| text.bytes().take_while(u8::is_ascii_digit).count();
    let mut end = usize::from(text.starts_with(['+', '-']));
    end += digits(&text[end..]);
    if text[end..].starts_with('.') {
        end += 1 + digits(&text[end + 1..]);
    }
    // An exponent without digits is an error, unlike other characters.
    if text[end..].starts_with(['e', 'E']) {
        end += 1;
        end += usize::from(text[end..].starts_with(['+', '-']));
        end += digits(&text[end..]);
    }
    text[..end].parse().ok()
}

/// The integer at the start of a text, as `strtol` reads it, and 0 if there is
/// none.  With base 0, `0x` starts a hexadecimal number and `0` an octal one.
pub fn leading_integer(text: &str, base: u32) -> i32 {
    let text = skip_space(text);
    let negative = text.starts_with('-');
    let text = text.strip_prefix(['+', '-']).unwrap_or(text);

    let hexadecimal = text.strip_prefix("0x").or(text.strip_prefix("0X"));
    let hexadecimal = hexadecimal.filter(|text| text.starts_with(|c: char| c.is_ascii_hexdigit()));
    let (digits, base) = match (base, hexadecimal) {
        (0, Some(digits)) => (digits, 16),
        (0, None) => (text, if text.starts_with('0') { 8 } else { 10 }),
        _ => (text, base),
    };

    let digits = digits.chars().map_while(|c| c.to_digit(base));
    let value = digits.fold(0_i64, |value, digit| {
        value.saturating_mul(i64::from(base)).saturating_add(i64::from(digit))
    });
    let value = match (negative, value) {
        (true, i64::MAX) => i64::MIN,
        (true, value) => -value,
        (false, value) => value,
    };
    // C++ keeps only the lower 32 bits of numbers which are too large.
    value as i32
}
