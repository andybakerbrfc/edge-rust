use log::warn;

use crate::domain::SourceProblem;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ParserOptions {
    /// 135 for version 1.35.  Files can ask for a minimum version.
    pub engine_version: u32,
    pub strictness: Strictness,
}

/// What happens to mistakes which can be ignored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Strictness {
    /// They are errors (`strict_errors`).
    Strict,
    /// They are logged as warnings.
    Warn,
    /// Nothing (`no_warnings`).
    Silent,
}

impl Strictness {
    /// Deals with a mistake which can be ignored (`DDF_WarnError` and
    /// `RAD_WarnError`).
    pub fn tolerate(self, problem: SourceProblem) -> Result<(), SourceProblem> {
        match self {
            Strictness::Strict => return Err(problem),
            Strictness::Warn | Strictness::Silent => self.warn(problem),
        }
        Ok(())
    }

    /// Deals with something which is no mistake in strict mode either
    /// (`DDF_Warning`).
    pub fn warn(self, problem: SourceProblem) {
        if self != Strictness::Silent {
            warn!("{problem}");
        }
    }

    /// As `warn`, with another target for the log message.  Whoever shows the
    /// messages can treat this one differently.
    pub fn warn_as(self, target: &str, problem: SourceProblem) {
        if self != Strictness::Silent {
            warn!(target: target, "{problem}");
        }
    }
}
