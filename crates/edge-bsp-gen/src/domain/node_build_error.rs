use std::fmt;
use std::io;

#[derive(Debug)]
pub enum NodeBuildError {
    Io(io::Error),
    /// The file does not start with `IWAD` or `PWAD`.
    NotAWad,
    /// The directory is not completely inside the file.
    BadDirectory,
    /// There is nothing to build.
    NoLevels,
    /// A level is damaged.
    BadLevel { level: String, reason: String },
    /// The node builder made a mistake.  It can also happen with unusual levels.
    Internal { level: String, reason: String },
}

impl fmt::Display for NodeBuildError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            NodeBuildError::Io(e) => write!(f, "{e}"),
            NodeBuildError::NotAWad => write!(f, "not a WAD file: no IWAD or PWAD id"),
            NodeBuildError::BadDirectory => write!(f, "Trouble reading wad directory"),
            NodeBuildError::NoLevels => write!(f, "No levels found in wad !"),
            NodeBuildError::BadLevel { level, reason } => write!(f, "{level}: {reason}"),
            NodeBuildError::Internal { level, reason } => {
                write!(f, "INTERNAL ERROR: {level}: {reason}")
            }
        }
    }
}

impl std::error::Error for NodeBuildError {}

impl From<io::Error> for NodeBuildError {
    fn from(e: io::Error) -> NodeBuildError {
        NodeBuildError::Io(e)
    }
}
