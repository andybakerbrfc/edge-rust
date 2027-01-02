use crate::domain::until_zero;

/// A file or lump which was read and can be parsed.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceText {
    /// Used in messages.
    pub name: String,
    pub text: Vec<u8>,
}

impl SourceText {
    /// Turns each byte into the character with the same number.
    ///
    /// The engine and its fonts work with bytes, not with UTF-8.  This way
    /// none are lost, and they can be turned back.
    pub fn decode(bytes: &[u8]) -> String {
        bytes.iter().map(|&b| char::from(b)).collect()
    }

    /// A line for a message, counted from 1.  `None` if it is empty.
    pub fn line(&self, number: u32) -> Option<String> {
        let line = self.text.split(|&c| c == b'\n').nth(number.checked_sub(1)? as usize)?;
        let line = until_zero(line.strip_suffix(b"\r").unwrap_or(line));
        Some(SourceText::decode(line)).filter(|line| !line.is_empty())
    }
}
