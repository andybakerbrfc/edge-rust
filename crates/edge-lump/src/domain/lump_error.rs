use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Debug)]
pub enum LumpError {
    Io(io::Error),
    /// The file does not start with `IWAD` or `PWAD`.
    NotAWad,
    /// The directory is not completely inside the file.
    BadDirectory,
    /// The lump is not completely inside the file.
    OutsideFile,
    NoSuchLump,
    /// The node builder failed, for this reason.
    NodesNotBuilt(String),
    /// Something went wrong with the GL nodes of a WAD.
    GlNodes { wad: PathBuf, reason: Box<LumpError> },
}

impl fmt::Display for LumpError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            LumpError::Io(e) => write!(f, "{e}"),
            LumpError::NotAWad => write!(f, "not a WAD file: no IWAD or PWAD id"),
            LumpError::BadDirectory => write!(f, "the WAD directory is damaged"),
            LumpError::OutsideFile => write!(f, "the lump is not completely in the file"),
            LumpError::NoSuchLump => write!(f, "no such lump"),
            LumpError::NodesNotBuilt(reason) => write!(f, "Building nodes failed: {reason}"),
            LumpError::GlNodes { wad, reason } => {
                write!(f, "Failed to build GL nodes for: {}: {reason}", wad.display())
            }
        }
    }
}

impl std::error::Error for LumpError {}

impl From<io::Error> for LumpError {
    fn from(e: io::Error) -> LumpError {
        LumpError::Io(e)
    }
}
