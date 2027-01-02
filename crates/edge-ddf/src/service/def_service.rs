use edge_core::domain::Definitions;
use edge_parse::domain::SourceText;

use crate::domain::{DefError, DefFile, DefKind};

pub trait DefService {
    /// Parses everything with definitions of this kind, in the order in which
    /// it is used.
    fn load(&self, kind: DefKind) -> Result<Vec<DefFile>, DefError>;

    /// Parses one text (`DDF_MainReadFile`).  Unlike the C++ code, this only
    /// returns the result.  It does not change any definitions.
    fn parse(&self, kind: DefKind, source: &SourceText) -> Result<DefFile, DefError>;

    /// Changes the definitions of the game as described in a file, see
    /// [`DefFile`].  Files must be applied in the order in which they are used.
    ///
    /// The kinds must be applied in the order of [`DefKind::ALL`], because
    /// definitions can name others: an unknown sound is a mistake.
    ///
    /// After an error, the entries before it have been applied.
    fn apply(&self, file: &DefFile, definitions: &mut Definitions) -> Result<(), DefError>;
}
