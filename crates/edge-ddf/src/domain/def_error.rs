use std::fmt;
use std::io;
use std::path::PathBuf;

use edge_parse::domain::SourceProblem;

#[derive(Debug)]
pub enum DefError {
    Io { path: PathBuf, reason: io::Error },
    /// The text cannot be parsed.
    Syntax(SourceProblem),
    /// The file starts with a `<...>` which is not a kind of definition.
    UnknownMarker(String),
    /// The file does not start with `<...>`.
    MissingMarker,
    /// There are no definitions of a kind which the engine needs.
    Missing(&'static str),
    /// A definition names another one which does not exist.  `entry` is the name
    /// with its brackets and its file.
    Reference { message: String, entry: String },
}

impl fmt::Display for DefError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DefError::Io { path, reason } => write!(f, "{}: {reason}", path.display()),
            DefError::Syntax(problem) => write!(f, "{problem}"),
            DefError::UnknownMarker(marker) => write!(f, "Unknown marker <{marker}> in DDF file"),
            DefError::MissingMarker => write!(f, "Missing <..> marker in DDF file"),
            DefError::Missing(message) => write!(f, "{message}"),
            DefError::Reference { message, entry } => {
                write!(f, "{message}\nError occurred in entry: {entry}")
            }
        }
    }
}

impl std::error::Error for DefError {}

impl From<SourceProblem> for DefError {
    fn from(problem: SourceProblem) -> DefError {
        DefError::Syntax(problem)
    }
}
