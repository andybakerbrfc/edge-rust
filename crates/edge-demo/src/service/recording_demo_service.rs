use super::{DemoError, DemoService, DemoStatus};
use crate::domain::{DemoTic, TicCommand};
use crate::port::{InboundGamePort, OutboundDemoPort, PendingAction};

/// Records the first level which is played, until it is exited.
pub struct RecordingDemoService {
    game: Box<dyn InboundGamePort>,
    demo: Box<dyn OutboundDemoPort>,
    started: bool,
    current: Option<CurrentTic>,
}

/// What is known before a tic.
struct CurrentTic {
    level_time: i32,
    effects_random: u8,
    commands: Vec<TicCommand>,
}

impl RecordingDemoService {
    pub fn new(game: Box<dyn InboundGamePort>, demo: Box<dyn OutboundDemoPort>) -> Self {
        Self {
            game,
            demo,
            started: false,
            current: None,
        }
    }
}

impl DemoService for RecordingDemoService {
    fn begin_tic(&mut self) {
        self.current = self.game.level_time().map(|level_time| CurrentTic {
            level_time,
            effects_random: self.game.effects_random(),
            commands: self.game.next_commands(),
        });
    }

    fn end_tic(&mut self) -> Result<(), DemoError> {
        let Some(tic) = self.current.take() else {
            return Ok(());
        };
        if self.game.level_time() == Some(tic.level_time) {
            return Ok(()); // the game is paused
        }
        if !self.started {
            self.demo.write_header(&self.game.header())?;
            self.started = true;
        }
        self.demo.write_tic(&DemoTic {
            effects_random: tic.effects_random,
            commands: tic.commands,
            state_hash: self.game.state_hash(),
        })?;
        Ok(())
    }

    fn update(&mut self) -> Result<DemoStatus, DemoError> {
        let action = self.game.pending_action();
        Ok(match action {
            PendingAction::None => DemoStatus::Active,
            // the actions which start the game
            _ if !self.started => DemoStatus::ActionPending,
            PendingAction::Continue => DemoStatus::ActionPending,
            PendingAction::ExitLevel => {
                self.demo.write_level_exit()?;
                DemoStatus::Complete
            }
            PendingAction::AbandonGame => DemoStatus::Abandoned,
        })
    }
}
