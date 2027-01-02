use log::info;

use crate::domain::NodeBuildError;
use crate::port::{InboundClockPort, InboundWadPort, OutboundGwaPort, OutboundProgressPort};
use crate::service::NodeBuilderService;
use crate::service::bsp_builder::BspBuilder;
use crate::service::build_progress::BuildProgress;
use crate::service::build_report::BuildReport;
use crate::service::gl_level::GlLevel;
use crate::service::gwa_file::gwa_file;
use crate::service::level::Level;
use crate::service::wad_levels::{LevelLumps, read_levels};

/// Uses the superblocks of glBSP: a partition is tested against a whole block of the
/// map before it is tested against the segs in it.
pub struct SuperblockNodeBuilderService {
    clock: Box<dyn InboundClockPort>,
    progress: Box<dyn OutboundProgressPort>,
}

impl SuperblockNodeBuilderService {
    pub fn new(
        clock: Box<dyn InboundClockPort>,
        progress: Box<dyn OutboundProgressPort>,
    ) -> SuperblockNodeBuilderService {
        SuperblockNodeBuilderService { clock, progress }
    }

    /// Build nodes for a single level (`HandleLevel`).
    fn handle_level(
        &self,
        lumps: &LevelLumps,
        progress: &mut BuildProgress,
        report: &BuildReport,
    ) -> Result<GlLevel, NodeBuildError> {
        progress.start_level();

        // -JL- Identify Hexen mode by presence of BEHAVIOR lump
        let doing_hexen = lumps.find("BEHAVIOR").is_some();
        let hexen = if doing_hexen { " (Hexen)" } else { "" };
        let message = format!("Building GL nodes on {}{hexen}", lumps.name());
        progress.message(&message);
        info!("GLBSP: {message}");

        let mut level = Level::load(lumps, doing_hexen, report)?;
        let tree = BspBuilder::build(&mut level, progress, report)?;
        Ok(GlLevel::new(lumps, &level, &tree, self.clock.now(), report))
    }
}

impl NodeBuilderService for SuperblockNodeBuilderService {
    fn build(
        &self,
        wad: &dyn InboundWadPort,
        gwa: &dyn OutboundGwaPort,
    ) -> Result<(), NodeBuildError> {
        let report = BuildReport::default();

        self.progress.message(&format!("Reading: {}", wad.name()));
        let levels = read_levels(wad, &report)?;
        if levels.is_empty() {
            return Err(NodeBuildError::NoLevels);
        }

        let mut progress = BuildProgress::new(&*self.progress, &wad.name(), levels.len());

        // loop over each level in the wad
        let mut gl_levels = Vec::new();
        for lumps in &levels {
            gl_levels.push(self.handle_level(lumps, &mut progress, &report)?);
            progress.end_level();
        }

        // writes all the lumps to the output wad
        info!("GLBSP: Saving WAD as {}", gwa.name());
        self.progress.message(&format!("Writing: {}", gwa.name()));
        gwa.write(&gwa_file(&gl_levels))?;

        report.show();
        Ok(())
    }
}
