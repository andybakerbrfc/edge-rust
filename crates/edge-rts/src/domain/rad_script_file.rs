use edge_core::domain::RadScriptMap;

use crate::domain::RadScriptDefineStore;

/// The contents of one RTS file or lump.
///
/// Reading a file changes nothing else.  `RadScriptService::load` combines the
/// results of all files.
#[derive(Clone, Debug, PartialEq)]
pub struct RadScriptFile {
    /// The names which later files can use: those of this file and of the ones
    /// before it.
    pub defines: RadScriptDefineStore,
    /// In the order of the text.
    pub blocks: Vec<RadScriptBlock>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RadScriptBlock {
    /// `#CLEARALL`: forget all scripts before this, including those of other
    /// files.
    ClearAll,
    Map(RadScriptMap),
}
