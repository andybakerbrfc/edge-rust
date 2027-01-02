use edge_core::domain::Definitions;

use crate::domain::DefError;

/// The last step after all files have been applied with
/// [`DefService`](crate::service::DefService) (`DDF_CleanUp`).
pub trait DefCompletionService {
    /// Checks that the definitions which the engine always needs exist, and that
    /// the names of things in other definitions are known.  Adds the default
    /// names, and a few images.
    ///
    /// After an error, the definitions are not usable.
    fn complete(&self, definitions: &mut Definitions) -> Result<(), DefError>;
}
