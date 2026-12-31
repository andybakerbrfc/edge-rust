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
            Strictness::Warn => warn!("{problem}"),
            Strictness::Silent => {}
        }
        Ok(())
    }
}
