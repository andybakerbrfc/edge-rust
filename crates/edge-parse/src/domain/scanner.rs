use crate::domain::numbers::{skip_space, split_float, split_integer};

/// Reads the parts of a text one after the other, as `sscanf` does.  After the
/// first one which is missing, all others are missing too.
///
/// The format `" %f : %f "` becomes:
///
/// ```
/// use edge_parse::domain::Scanner;
///
/// let mut scanner = Scanner::new("20 : 100");
/// let (amount, limit) = (scanner.float(), scanner.character(':').float());
/// assert_eq!((amount, limit), (Some(20.0), Some(100.0)));
/// ```
#[derive(Clone, Debug)]
pub struct Scanner<'a> {
    /// `None` after something was missing.
    rest: Option<&'a str>,
}

impl<'a> Scanner<'a> {
    pub fn new(text: &'a str) -> Scanner<'a> {
        Scanner { rest: Some(text) }
    }

    fn step<T>(&mut self, split: impl FnOnce(&'a str) -> Option<(T, &'a str)>) -> Option<T> {
        let (value, rest) = self.rest.take().and_then(split)?;
        self.rest = Some(rest);
        Some(value)
    }

    /// White space, and then this character (` :`).
    pub fn character(&mut self, wanted: char) -> &mut Self {
        self.step(|text| Some(((), skip_space(text).strip_prefix(wanted)?)));
        self
    }

    /// This character, without white space before it (`:`).
    pub fn exact_character(&mut self, wanted: char) -> &mut Self {
        self.step(|text| Some(((), text.strip_prefix(wanted)?)));
        self
    }

    /// `%f`
    pub fn float(&mut self) -> Option<f32> {
        self.step(split_float)
    }

    /// `%i`: a decimal, hexadecimal (`0x1F`) or octal (`010`) number
    pub fn integer(&mut self) -> Option<i32> {
        self.step(|text| split_integer(text, 0))
    }

    /// `%d`
    pub fn decimal(&mut self) -> Option<i32> {
        self.step(|text| split_integer(text, 10))
    }

    /// `%2x`: a hexadecimal number with up to `width` characters, including a
    /// sign or `0x`
    pub fn hexadecimal(&mut self, width: usize) -> Option<i32> {
        self.step(|text| {
            let text = skip_space(text);
            let end = text.char_indices().nth(width).map_or(text.len(), |(end, _)| end);
            let (value, unused) = split_integer(&text[..end], 16)?;
            Some((value, &text[end - unused.len()..]))
        })
    }

    /// Nothing was missing so far.
    pub fn is_ok(&self) -> bool {
        self.rest.is_some()
    }
}
