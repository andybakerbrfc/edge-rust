use super::{DemoHeader, DemoTic};

/// A recorded game on one level.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Demo {
    pub header: DemoHeader,
    pub tics: Vec<DemoTic>,
    /// Whether the recording goes on until the exit of the level.  It does not if the
    /// player quit before, or started another game.
    pub level_exited: bool,
}
