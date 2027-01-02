use std::io;

use crate::domain::{DemoHeader, DemoTic};

/// The file which is being recorded.  Each method writes everything at once, so that
/// nothing is lost if the program ends.
pub trait OutboundDemoPort {
    /// Called once, before the first tic.
    fn write_header(&mut self, header: &DemoHeader) -> io::Result<()>;

    fn write_tic(&mut self, tic: &DemoTic) -> io::Result<()>;

    /// Called after the last tic, only if the level was exited.
    fn write_level_exit(&mut self) -> io::Result<()>;
}
