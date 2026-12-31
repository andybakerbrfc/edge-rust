use std::fmt;

/// A mistake in a text, and where it is.
#[derive(Clone, Debug, PartialEq)]
pub struct SourceProblem {
    pub message: String,
    /// The name of the file or lump.
    pub source: String,
    pub line: u32,
    /// The entry which contains it, with its brackets.
    pub entry: Option<String>,
    pub line_text: Option<String>,
}

impl fmt::Display for SourceProblem {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "{}", self.message)?;
        write!(f, "Error occurred near line {} of {}", self.line, self.source)?;
        if let Some(entry) = &self.entry {
            write!(f, "\nError occurred in entry: {entry}")?;
        }
        if let Some(text) = &self.line_text {
            write!(f, "\nLine contents: {text}")?;
        }
        Ok(())
    }
}

impl std::error::Error for SourceProblem {}
