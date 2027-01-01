use crate::port::OutboundProgressPort;

const PROGRESS_STEP: i32 = 2; // percent

/// Calculates how much of the WAD is ready (`GB_DisplaySetBar` and others in
/// `l_glbsp.cc`, and `nodebuildcomms_t`).
pub(super) struct BuildProgress<'a> {
    port: &'a dyn OutboundProgressPort,
    wad_name: String,
    build_limit: i32,
    build_perc: i32,
    /// Position in the level, up to 1000.
    pub(super) build_pos: i32,
    /// Position in the WAD, 10 for each level.
    file_pos: i32,
}

impl<'a> BuildProgress<'a> {
    pub(super) fn new(
        port: &'a dyn OutboundProgressPort,
        wad: &str,
        levels: usize,
    ) -> BuildProgress<'a> {
        // determine wad filename
        let wad_name = wad.rsplit(['/', '\\', ':']).next().unwrap_or(wad).to_owned();
        BuildProgress {
            port,
            wad_name,
            build_limit: levels as i32 * 10,
            build_perc: 0,
            build_pos: 0,
            file_pos: 0,
        }
    }

    pub(super) fn message(&self, text: &str) {
        self.port.message(&format!("{}: {text}\n", self.wad_name));
    }

    pub(super) fn start_level(&mut self) {
        self.build_pos = 0;
    }

    pub(super) fn end_level(&mut self) {
        self.file_pos += 10;
        self.set_bar(self.file_pos);
    }

    /// Shows `build_pos` after it has changed.
    pub(super) fn update(&mut self) {
        self.set_bar(self.file_pos + self.build_pos / 100);
    }

    fn set_bar(&mut self, count: i32) {
        if count > self.build_limit {
            return;
        }
        let perc = count * 100 / self.build_limit;
        if perc >= self.build_perc + PROGRESS_STEP {
            self.build_perc = perc;
            self.port.progress(perc);
        }
    }
}
