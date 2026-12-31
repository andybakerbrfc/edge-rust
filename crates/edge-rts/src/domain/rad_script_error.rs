use std::fmt;
use std::io;
use std::path::PathBuf;

use edge_parse::domain::SourceProblem;

#[derive(Debug)]
pub enum RadScriptError {
    Io { path: PathBuf, reason: io::Error },
    /// The script cannot be parsed.
    Syntax(SourceProblem),
}

impl fmt::Display for RadScriptError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            RadScriptError::Io { path, reason } => write!(f, "{}: {reason}", path.display()),
            RadScriptError::Syntax(problem) => write!(f, "{problem}"),
        }
    }
}

impl std::error::Error for RadScriptError {}

impl From<SourceProblem> for RadScriptError {
    fn from(problem: SourceProblem) -> RadScriptError {
        RadScriptError::Syntax(problem)
    }
}
