use super::TicCommand;

/// One tic in which the game advanced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemoTic {
    /// State of the random numbers for effects (`M_Random`) before the tic.  Menus and the
    /// wipe between screens use the same numbers, so it does not follow from the earlier tics.
    pub effects_random: u8,
    /// What each player did.
    pub commands: Vec<TicCommand>,
    /// Checksum of the state of the game after the tic.
    pub state_hash: u64,
}
