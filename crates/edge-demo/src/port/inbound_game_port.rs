use crate::domain::{DemoHeader, TicCommand};

/// The running game.
pub trait InboundGamePort {
    /// Number of tics since the level started, or `None` if no level is being played.  It
    /// does not change while the game is paused.
    fn level_time(&self) -> Option<i32>;

    /// What the game will do before the next picture.
    fn pending_action(&self) -> PendingAction;

    /// Describes the current level.
    fn header(&self) -> DemoHeader;

    /// The commands which the next tic will use.
    fn next_commands(&self) -> Vec<TicCommand>;

    /// State of the random numbers for effects.
    fn effects_random(&self) -> u8;

    /// Checksum of the state of the game.
    fn state_hash(&self) -> u64;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingAction {
    None,
    /// The game goes on, for example after starting the level again for a dead player.
    Continue,
    /// The players have finished the level.
    ExitLevel,
    /// Another game or the title screen replaces this one.
    AbandonGame,
}
