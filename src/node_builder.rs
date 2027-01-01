//! Lets the C++ code build GL nodes with the crate `edge-bsp-gen`.

#![allow(non_snake_case)]

use std::ffi::{CStr, OsStr, c_char, c_int};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

use edge_bsp_gen::adapter::{GwaFileAdapter, SystemClockAdapter, WadFileAdapter};
use edge_bsp_gen::domain::NodeBuildError;
use edge_bsp_gen::port::OutboundProgressPort;
use edge_bsp_gen::service::{NodeBuilderService, SuperblockNodeBuilderService};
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

// ---- Interface for the C++ code (declared in cpp/src/l_glbsp.h) ----

/// Attempt to build nodes for the WAD file containing the given
/// WAD file.  Returns true if successful, otherwise false.
///
/// # Safety
///
/// Both parameters must be C strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn GB_BuildNodes(filename: *const c_char, outname: *const c_char) -> bool {
    // SAFETY: see above
    let (wad, gwa) = unsafe { (CStr::from_ptr(filename), CStr::from_ptr(outname)) };
    let wad = Path::new(OsStr::from_bytes(wad.to_bytes()));
    let gwa = Path::new(OsStr::from_bytes(gwa.to_bytes()));

    debug!("GB_BuildNodes: STARTED");
    debug!("# source: '{}'", wad.display());
    debug!("#   dest:  '{}'", gwa.display());

    match build_nodes(wad, gwa) {
        Ok(()) => {
            debug!("GB_BuildNodes: SUCCESS");
            true
        }
        Err(error) => {
            error!("GLBSP: Building FAILED: {error}");
            false
        }
    }
}
