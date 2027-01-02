use edge_parse::domain::SourceText;

use crate::domain::RadScriptError;

/// The places which contain scripts, such as WAD files.
pub trait InboundScriptPort {
    /// All scripts, in the order in which they are used.  Later ones replace
    /// the scripts of the same map in earlier ones.
    fn sources(&self) -> Result<Vec<SourceText>, RadScriptError>;
}
