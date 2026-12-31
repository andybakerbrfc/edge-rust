use std::fmt;
use std::io;
use std::path::PathBuf;

use edge_parse::domain::SourceProblem;

use crate::domain::DefKind;

#[derive(Debug)]
pub enum DefError {
    Io { path: PathBuf, reason: io::Error },
    /// The text cannot be parsed.
    Syntax(SourceProblem),
    /// The file starts with a `<...>` which is not a kind of definition.
    UnknownMarker(String),
    /// The file does not start with `<...>`.
    MissingMarker,
    /// There are no models for this kind of definitions yet.
    NoModel(DefKind),
}

impl fmt::Display for DefError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DefError::Io { path, reason } => write!(f, "{}: {reason}", path.display()),
            DefError::Syntax(problem) => write!(f, "{problem}"),
            DefError::UnknownMarker(marker) => write!(f, "Unknown marker <{marker}> in DDF file"),
            DefError::MissingMarker => write!(f, "Missing <..> marker in DDF file"),
            DefError::NoModel(kind) => write!(f, "<{}> has no models yet", kind.marker()),
        }
    }
}

impl std::error::Error for DefError {}

impl From<SourceProblem> for DefError {
    fn from(problem: SourceProblem) -> DefError {
        DefError::Syntax(problem)
    }
}
