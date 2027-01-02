use std::fmt;

/// A lump name: up to 8 bytes in upper case, filled up with zeros.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LumpName([u8; 8]);

impl LumpName {
    /// `None` when the name is longer than 8 bytes.
    pub fn new(name: &str) -> Option<LumpName> {
        let mut raw = [0; 8];
        raw.get_mut(..name.len())?.copy_from_slice(name.as_bytes());
        Some(LumpName::from_raw(raw))
    }

    /// Takes a name from a WAD directory.  Some tools leave rubbish after the
    /// first zero, which is not part of the name.
    pub fn from_raw(mut raw: [u8; 8]) -> LumpName {
        let len = raw.iter().position(|&b| b == 0).unwrap_or(8);
        raw[len..].fill(0);
        raw.make_ascii_uppercase();
        LumpName(raw)
    }

    pub fn as_bytes(&self) -> &[u8] {
        let len = self.0.iter().position(|&b| b == 0).unwrap_or(8);
        &self.0[..len]
    }
}

impl fmt::Display for LumpName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.as_bytes().escape_ascii())
    }
}

impl fmt::Debug for LumpName {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "LumpName({self})")
    }
}
