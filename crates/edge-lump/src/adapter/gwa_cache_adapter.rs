use std::ffi::OsString;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use log::{debug, info};

use crate::adapter::WadArchiveAdapter;
use crate::domain::LumpError;
use crate::port::{InboundArchivePort, InboundGlNodesPort, OutboundNodeBuilderPort};

/// The extension of files with GL nodes.
const EDGEGWAEXT: &str = "gwa";

/// Keeps "GWA" files, so that the nodes of a WAD are built only once.
pub struct GwaCacheAdapter {
    cache_dir: PathBuf,
    builder: Box<dyn OutboundNodeBuilderPort>,
}

impl GwaCacheAdapter {
    pub fn new(cache_dir: PathBuf, builder: Box<dyn OutboundNodeBuilderPort>) -> GwaCacheAdapter {
        GwaCacheAdapter { cache_dir, builder }
    }

    /// Determine the full path filename for the cached version.
    ///
    /// It contains the start of the hash of the WAD directory.
    /// This is used to disambiguate cached GWA filenames.
    fn cached_file(&self, wad: &Path) -> Result<PathBuf, LumpError> {
        let hash = WadArchiveAdapter::open(wad)?.directory_hash();

        let mut name = OsString::from(wad.file_stem().unwrap_or_default());
        name.push(format!(
            "-{:02X}{:02X}{:02X}-{:02X}{:02X}{:02X}.{EDGEGWAEXT}",
            hash[0], hash[1], hash[2], hash[3], hash[4], hash[5]
        ));
        Ok(self.cache_dir.join(name))
    }
}

impl InboundGlNodesPort for GwaCacheAdapter {
    fn open(&self, wad: &Path) -> Result<Box<dyn InboundArchivePort>, LumpError> {
        // Determine the full path filename for "local" (same-directory) version
        let local = wad.with_extension(EDGEGWAEXT);
        let cached = self.cached_file(wad)?;

        // If both exist, use the local one.
        // If neither exist, create one in the cache directory.
        let gwa = if is_up_to_date(&local, wad)? {
            local
        } else {
            if !is_up_to_date(&cached, wad)? {
                info!("Building GL Nodes for: {}", wad.display());
                self.builder.build(wad, &cached).map_err(LumpError::NodesNotBuilt)?;
            }
            cached
        };
        debug!("Actual_GWA_filename: {}", gwa.display());
        Ok(Box::new(WadArchiveAdapter::open(&gwa)?))
    }
}

/// Check whether the gwa is out of date.  False if there is no such file.
fn is_up_to_date(gwa: &Path, wad: &Path) -> Result<bool, LumpError> {
    let Ok(gwa) = File::open(gwa) else {
        return Ok(false);
    };
    Ok(modified_time(&File::open(wad)?)? <= modified_time(&gwa)?)
}

/// In whole seconds, as in the C++ code: some file systems do not store
/// anything more precise.
fn modified_time(file: &File) -> Result<u64, LumpError> {
    let time = file.metadata()?.modified()?;
    Ok(time.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs())
}
