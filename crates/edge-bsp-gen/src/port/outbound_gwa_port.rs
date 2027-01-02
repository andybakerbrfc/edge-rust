use std::io;

/// The file for the GL nodes.
pub trait OutboundGwaPort {
    /// Only for messages.
    fn name(&self) -> String;

    /// Writes the complete file.  Only called after all levels have been built.
    fn write(&self, data: &[u8]) -> io::Result<()>;
}
