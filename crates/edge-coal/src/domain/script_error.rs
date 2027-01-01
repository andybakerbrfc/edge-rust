use std::fmt;

/// The details are in the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScriptError {
    /// This script, or one before it, has errors.
    Compile,
    /// The script was stopped.
    Run,
}

impl fmt::Display for ScriptError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ScriptError::Compile => write!(f, "the coal script has errors"),
            ScriptError::Run => write!(f, "the coal script terminated with an error"),
        }
    }
}

impl std::error::Error for ScriptError {}
