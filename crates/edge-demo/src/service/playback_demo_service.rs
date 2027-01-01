use log::warn;

use super::{DemoError, DemoService, DemoStatus};
use crate::domain::Demo;
use crate::port::{InboundGamePort, OutboundGamePort, PendingAction};

/// Plays a demo, and compares the state of the game after each tic.  The caller has to start
/// the game which the header describes.
///
/// The player can still pause the game.  Any other action, such as a cheat, is found as a
/// difference.
pub struct PlaybackDemoService {
    game: Box<dyn InboundGamePort>,
    control: Box<dyn OutboundGamePort>,
    demo: Demo,
    /// How many tics have been played.
    played: usize,
    /// Time of the level before the current tic.
    level_time: Option<i32>,
}

impl PlaybackDemoService {
    pub fn new(
        game: Box<dyn InboundGamePort>,
        control: Box<dyn OutboundGamePort>,
        demo: Demo,
    ) -> Self {
        Self {
            game,
            control,
            demo,
            played: 0,
            level_time: None,
        }
    }
}

impl DemoService for PlaybackDemoService {
    fn begin_tic(&mut self) {
        self.level_time = self.game.level_time();
        if self.level_time.is_some()
            && let Some(tic) = self.demo.tics.get(self.played)
        {
            self.control.set_effects_random(tic.effects_random);
            self.control.set_next_commands(&tic.commands);
        }
    }

    fn end_tic(&mut self) -> Result<(), DemoError> {
        let Some(level_time) = self.level_time.take() else {
            return Ok(());
        };
        if self.game.level_time() == Some(level_time) {
            return Ok(()); // the game is paused
        }
        let Some(tic) = self.demo.tics.get(self.played) else {
            return Ok(());
        };
        if self.played == 0 {
            for difference in self.demo.header.differences(&self.game.header()) {
                warn!("The game is not the same as in the demo: {difference}");
            }
        }
        self.played += 1;
        let actual = self.game.state_hash();
        if actual != tic.state_hash {
            return Err(DemoError::Differs {
                tic: self.played,
                expected: tic.state_hash,
                actual,
            });
        }
        Ok(())
    }

    fn update(&mut self) -> Result<DemoStatus, DemoError> {
        let action = self.game.pending_action();
        let tic = self.played;
        if tic == self.demo.tics.len() {
            return if self.demo.level_exited && action != PendingAction::ExitLevel {
                Err(DemoError::NotExited { tic })
            } else {
                Ok(DemoStatus::Complete)
            };
        }
        match action {
            PendingAction::None => Ok(DemoStatus::Active),
            // the actions which start the game
            _ if tic == 0 => Ok(DemoStatus::ActionPending),
            PendingAction::Continue => Ok(DemoStatus::ActionPending),
            PendingAction::ExitLevel => Err(DemoError::ExitedEarly { tic }),
            PendingAction::AbandonGame => Ok(DemoStatus::Abandoned),
        }
    }
}
