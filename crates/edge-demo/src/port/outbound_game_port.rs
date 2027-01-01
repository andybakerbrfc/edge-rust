use crate::domain::TicCommand;

/// Controls the running game, in place of its players.
pub trait OutboundGamePort {
    /// Replaces the commands which the next tic will use.
    fn set_next_commands(&self, commands: &[TicCommand]);

    /// Sets the state of the random numbers for effects.
    fn set_effects_random(&self, state: u8);
}
