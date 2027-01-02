//! Builds GL nodes with the crate `edge-bsp-gen`.

use std::ffi::c_int;
use std::path::Path;

use edge_bsp_gen::adapter::{GwaFileAdapter, SystemClockAdapter, WadFileAdapter};
use edge_bsp_gen::domain::NodeBuildError;
use edge_bsp_gen::port::OutboundProgressPort;
use edge_bsp_gen::service::{NodeBuilderService, SuperblockNodeBuilderService};
use edge_lump::port::OutboundNodeBuilderPort;
use log::{debug, error};

use crate::bridge;

/// Shows the progress on the startup screen.
struct StartupProgressAdapter;

impl OutboundProgressPort for StartupProgressAdapter {
    fn message(&self, text: &str) {
        bridge::E_NodeMessage(text);
    }

    fn progress(&self, percent: i32) {
        bridge::bridge_node_progress(percent as c_int);
    }
}

fn build_nodes(wad: &Path, gwa: &Path) -> Result<(), NodeBuildError> {
    let service = SuperblockNodeBuilderService::new(
        Box::new(SystemClockAdapter),
        Box::new(StartupProgressAdapter),
    );
    service.build(&WadFileAdapter::open(wad)?, &GwaFileAdapter::new(gwa))
}

/// Builds missing GL nodes for the crate `edge-lump`.
pub struct NodeBuilderAdapter;

impl OutboundNodeBuilderPort for NodeBuilderAdapter {
    fn build(&self, wad: &Path, gwa: &Path) -> Result<(), String> {
        debug!("GB_BuildNodes: STARTED");
        debug!("# source: '{}'", wad.display());
        debug!("#   dest:  '{}'", gwa.display());

        match build_nodes(wad, gwa) {
            Ok(()) => {
                debug!("GB_BuildNodes: SUCCESS");
                Ok(())
            }
            Err(error) => {
                error!("GLBSP: Building FAILED: {error}");
                Err(error.to_string())
            }
        }
    }
}
