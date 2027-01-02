use edge_parse::domain::SourceText;

use crate::domain::{DefError, DefKind};

/// The places which contain definitions, such as WAD files.
pub trait InboundDefinitionPort {
    /// All texts with definitions of this kind, in the order in which they are
    /// used.  Later ones replace definitions in earlier ones.
    fn sources(&self, kind: DefKind) -> Result<Vec<SourceText>, DefError>;
}
