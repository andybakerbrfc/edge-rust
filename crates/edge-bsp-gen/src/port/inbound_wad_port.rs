use std::io;

/// The WAD file with the levels.
pub trait InboundWadPort {
    /// Only for messages.
    fn name(&self) -> String;

    /// Fills `buffer` with the bytes from `position` on.  Returns how many there are:
    /// less than asked for only at the end of the file.
    fn read_at(&self, position: u64, buffer: &mut [u8]) -> io::Result<usize>;
}
