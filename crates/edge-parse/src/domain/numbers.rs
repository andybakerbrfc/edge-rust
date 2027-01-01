use crate::domain::{is_space, starts_with_ignore_case};

pub(crate) fn skip_space(text: &str) -> &str {
    let spaces = text.bytes().take_while(|&c| is_space(c)).count();
    &text[spaces..]
}

/// The number at the start of a text, as `sscanf` with `%f` reads it.  Other
/// characters after it are ignored.
///
/// A number which starts with `0x` is hexadecimal, such as `0x1F` or `0x1.8P3`.
///
/// `INF`, `INFINITY` and `NAN` are numbers too, in upper or lower case.
pub fn leading_float(text: &str) -> Option<f32> {
    split_float(text).map(|(value, _)| value)
}

/// As [`leading_float`], and returns the rest of the text.
pub(crate) fn split_float(text: &str) -> Option<(f32, &str)> {
    let text = skip_space(text);
    let unsigned = text.strip_prefix(['+', '-']).unwrap_or(text);
    if let Some(number) = unsigned.strip_prefix("0x").or(unsigned.strip_prefix("0X")) {
        let (value, rest) = split_hexadecimal_float(number)?;
        return Some((if text.starts_with('-') { -value } else { value }, rest));
    }

    if unsigned.starts_with(['i', 'I', 'n', 'N']) {
        let (value, rest) = split_special_float(unsigned)?;
        return Some((if text.starts_with('-') { -value } else { value }, rest));
    }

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
    Some((text[..end].parse().ok()?, &text[end..]))
}

/// `INF`, `INFINITY`, `NAN` or `NAN(...)`.  As in `sscanf`, a longer word which
/// is started must be finished: `INFI` and `NAN(` are errors, but not `INFX`.
fn split_special_float(text: &str) -> Option<(f32, &str)> {
    let starts_with = |start: &str| starts_with_ignore_case(text.as_bytes(), start.as_bytes());
    if starts_with("INFINITY") {
        return Some((f32::INFINITY, &text[8..]));
    }
    if starts_with("INF") {
        return (!starts_with("INFI")).then_some((f32::INFINITY, &text[3..]));
    }
    if !starts_with("NAN") {
        return None;
    }
    // C++ stores the number in the brackets in unused bits.  Nothing reads it.
    if let Some(rest) = text[3..].strip_prefix('(') {
        let end = rest.find(|c: char| !c.is_ascii_alphanumeric() && c != '_')?;
        return Some((f32::NAN, rest[end..].strip_prefix(')')?));
    }
    Some((f32::NAN, &text[3..]))
}

/// A hexadecimal number after its `0x`.  The digits after `P` are decimal, and
/// say how often the number is doubled.
fn split_hexadecimal_float(text: &str) -> Option<(f32, &str)> {
    let mut mantissa = 0_u64;
    let mut exponent = 0_i64;
    let mut has_digits = false;
    let mut after_point = false;
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some(digit) = c.to_digit(16) {
            has_digits = true;
            if mantissa < 1 << 48 {
                mantissa = mantissa * 16 + u64::from(digit);
                exponent -= if after_point { 4 } else { 0 };
            } else {
                // More digits only matter for rounding: is there one which is not 0?
                mantissa |= u64::from(digit != 0);
                exponent += if after_point { 0 } else { 4 };
            }
        } else if c == '.' && !after_point {
            after_point = true;
        } else {
            break;
        }
        rest = &rest[1..];
    }
    if !has_digits {
        return None;
    }

    // An exponent without digits is an error, as in decimal numbers.
    if let Some(power) = rest.strip_prefix(['p', 'P']) {
        let digits = power.strip_prefix(['+', '-']).unwrap_or(power);
        let count = digits.bytes().take_while(u8::is_ascii_digit).count();
        rest = &digits[count..];
        let digits = digits.bytes().map_while(|c| char::from(c).to_digit(10));
        let size = digits.map(i64::from).reduce(|size, digit| {
            size.saturating_mul(10).saturating_add(digit)
        })?;
        exponent = exponent.saturating_add(if power.starts_with('-') { -size } else { size });
    }

    // The mantissa has at most 52 bits, so `f64` stores it exactly, and only the
    // last conversion rounds.  Beyond 2^400, the result is 0 or infinite anyway.
    let value = (mantissa as f64 * 2_f64.powi(exponent.clamp(-400, 400) as i32)) as f32;
    Some((value, rest))
}

/// The integer at the start of a text, as `strtol` reads it, and 0 if there is
/// none.  With base 0, `0x` starts a hexadecimal number and `0` an octal one.
pub fn leading_integer(text: &str, base: u32) -> i32 {
    split_integer(text, base).map_or(0, |(value, _)| value)
}

/// As [`leading_integer`], and returns the rest of the text.  `None` if there is
/// no number.
pub(crate) fn split_integer(text: &str, base: u32) -> Option<(i32, &str)> {
    let text = skip_space(text);
    let negative = text.starts_with('-');
    let text = text.strip_prefix(['+', '-']).unwrap_or(text);

    // Without digits after it, `0x` is an error in `sscanf`, and 0 in `strtol`.
    let hexadecimal = text.strip_prefix("0x").or(text.strip_prefix("0X"));
    let (digits, base) = match (base, hexadecimal) {
        (0 | 16, Some(digits)) => (digits, 16),
        (0, None) => (text, if text.starts_with('0') { 8 } else { 10 }),
        _ => (text, base),
    };

    let count = digits.chars().take_while(|c| c.is_digit(base)).count();
    if count == 0 {
        return None;
    }
    let (digits, rest) = digits.split_at(count);
    let value = digits.chars().filter_map(|c| c.to_digit(base)).fold(0_i64, |value, digit| {
        value.saturating_mul(i64::from(base)).saturating_add(i64::from(digit))
    });
    let value = match (negative, value) {
        (true, i64::MAX) => i64::MIN,
        (true, value) => -value,
        (false, value) => value,
    };
    // C++ keeps only the lower 32 bits of numbers which are too large.
    Some((value as i32, rest))
}

/// `(int)value` in C++ on x86: numbers which do not fit become the smallest
/// integer.  In Rust, `as` returns the nearest one.
pub fn to_integer(value: f32) -> i32 {
    // -2^31 to 2^31, which `f32` can store exactly
    let fits = (-2147483648.0..2147483648.0).contains(&value);
    if fits { value as i32 } else { i32::MIN }
}
