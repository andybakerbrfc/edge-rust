use crate::domain::NodeBuildError;
use crate::port::{InboundWadPort, OutboundGwaPort};

/// Builds GL nodes.
pub trait NodeBuilderService {
    /// Attempt to build nodes for all levels of `wad`, and write them to `gwa`
    /// (`GlbspBuildNodes`).  Nothing is written if one of them fails.
    fn build(
        &self,
        wad: &dyn InboundWadPort,
        gwa: &dyn OutboundGwaPort,
    ) -> Result<(), NodeBuildError>;
}
