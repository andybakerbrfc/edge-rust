use std::{fmt, io};

/// Records a game, or plays a recorded one.  The main loop calls the methods.
pub trait DemoService {
    /// Call before each tic of the game.
    fn begin_tic(&mut self);

    /// Call after each tic of the game.
    fn end_tic(&mut self) -> Result<(), DemoError>;

    /// Call before the game performs its pending action, which can load another level, and
    /// after each tic.
    fn update(&mut self) -> Result<DemoStatus, DemoError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoStatus {
    /// The demo goes on, or the level has not started yet.
    Active,
    /// As `Active`, but the game must perform its pending action before the next tic.  A demo
    /// does not contain when pictures are drawn, so this must not depend on it.
    ActionPending,
    /// While recording: the level was exited.  While playing: all tics were the same.
    Complete,
    /// The player has started another game.
    Abandoned,
}

#[derive(Debug)]
pub enum DemoError {
    /// The demo could not be written.
    File(io::Error),
    /// While playing: the state of the game is not the recorded one after this tic.  The
    /// first tic is 1.
    Differs { tic: usize, expected: u64, actual: u64 },
    /// While playing: the level was exited after this tic, but the demo goes on.
    ExitedEarly { tic: usize },
    /// While playing: the level should have been exited after this tic.
    NotExited { tic: usize },
}

impl fmt::Display for DemoError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::File(error) => write!(f, "Unable to record the demo: {error}"),
            Self::Differs { tic, expected, actual } => write!(
                f,
                "The game differs from the demo in tic {tic}: \
                 the checksum is {actual:016x} instead of {expected:016x}"
            ),
            Self::ExitedEarly { tic } => {
                write!(f, "The game differs from the demo: the level ends after tic {tic}")
            }
            Self::NotExited { tic } => {
                write!(f, "The game differs from the demo: the level goes on after tic {tic}")
            }
        }
    }
}

impl std::error::Error for DemoError {}

impl From<io::Error> for DemoError {
    fn from(error: io::Error) -> Self {
        Self::File(error)
    }
}
