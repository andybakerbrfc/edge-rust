use std::fmt;
use std::ops::Deref;
use std::sync::Arc;

use super::lump_error::LumpError;

/// C++ reads numbers directly from the data, and needs this alignment.
const ALIGNMENT: usize = 16;

/// The contents of a lump.  Cloning it does not copy them, but counts one user
/// more.
///
/// The memory is freed when the last clone goes out of scope.
///
/// C++ uses the same memory.  So the contents are aligned to 16 bytes, and a
/// zero byte follows them, which ends the text in lumps which are read as text.
/// This also gives empty lumps an address of their own.
#[derive(Clone)]
pub struct LumpData(Arc<Contents>);

struct Contents {
    /// Never changes, so the contents stay at the same address.
    memory: Box<[u8]>,
    /// The position of the first byte in `memory`.
    start: usize,
    len: usize,
}

impl LumpData {
    /// `fill` writes the contents directly into their final place, which has
    /// `len` bytes.
    pub fn read_with(
        len: usize,
        fill: impl FnOnce(&mut [u8]) -> Result<(), LumpError>,
    ) -> Result<LumpData, LumpError> {
        let mut memory = vec![0; len + ALIGNMENT].into_boxed_slice();
        // usually 0
        let start = memory.as_ptr().addr().wrapping_neg() % ALIGNMENT;
        fill(&mut memory[start..start + len])?;
        Ok(LumpData(Arc::new(Contents { memory, start, len })))
    }

    /// Is this the only clone?
    pub(crate) fn is_unused(&self) -> bool {
        Arc::strong_count(&self.0) == 1
    }
}

impl Deref for LumpData {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.0.memory[self.0.start..][..self.0.len]
    }
}

/// Copies the contents.
impl From<&[u8]> for LumpData {
    fn from(contents: &[u8]) -> LumpData {
        let copy = |memory: &mut [u8]| {
            memory.copy_from_slice(contents);
            Ok(())
        };
        LumpData::read_with(contents.len(), copy).expect("copying does not fail")
    }
}

impl PartialEq for LumpData {
    fn eq(&self, other: &LumpData) -> bool {
        **self == **other
    }
}

impl Eq for LumpData {}

impl fmt::Debug for LumpData {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_tuple("LumpData").field(&&**self).finish()
    }
}
