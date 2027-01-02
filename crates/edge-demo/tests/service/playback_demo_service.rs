//! Unit tests for `src/service/playback_demo_service.rs`.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use edge_demo::domain::{Demo, DemoHeader, DemoTic, TicCommand};
use edge_demo::port::{InboundGamePort, OutboundGamePort, PendingAction};
use edge_demo::service::{DemoError, DemoService, DemoStatus, PlaybackDemoService};

use crate::common;

/// A game whose state is the sum of everything it was told.
struct Game {
    level_time: Cell<Option<i32>>,
    action: Cell<PendingAction>,
    random: Cell<u8>,
    commands: RefCell<Vec<TicCommand>>,
    state: Cell<u64>,
}

struct GameAdapter(Rc<Game>);

impl InboundGamePort for GameAdapter {
    fn level_time(&self) -> Option<i32> {
        self.0.level_time.get()
    }

    fn pending_action(&self) -> PendingAction {
        self.0.action.get()
    }

    fn header(&self) -> DemoHeader {
        common::header()
    }

    fn next_commands(&self) -> Vec<TicCommand> {
        self.0.commands.borrow().clone()
    }

    fn effects_random(&self) -> u8 {
        self.0.random.get()
    }

    fn state_hash(&self) -> u64 {
        self.0.state.get()
    }
}

impl OutboundGamePort for GameAdapter {
    fn set_next_commands(&self, commands: &[TicCommand]) {
        self.0.commands.replace(commands.to_vec());
    }

    fn set_effects_random(&self, state: u8) {
        self.0.random.set(state);
    }
}

fn tic(effects_random: u8, buttons: u8, state_hash: u64) -> DemoTic {
    DemoTic {
        effects_random,
        commands: vec![TicCommand { buttons, ..TicCommand::default() }],
        state_hash,
    }
}

struct Test {
    game: Rc<Game>,
    service: PlaybackDemoService,
}

impl Test {
    /// Plays two tics, with the states 11 and 33.
    fn new(level_exited: bool) -> Self {
        let game = Rc::new(Game {
            level_time: Cell::new(Some(0)),
            action: Cell::new(PendingAction::None),
            random: Cell::new(99),
            commands: RefCell::default(),
            state: Cell::new(0),
        });
        let demo = Demo {
            header: common::header(),
            tics: vec![tic(10, 1, 11), tic(20, 2, 33)],
            level_exited,
        };
        let service = PlaybackDemoService::new(
            Box::new(GameAdapter(game.clone())),
            Box::new(GameAdapter(game.clone())),
            demo,
        );
        Self { game, service }
    }

    fn tic(&mut self, paused: bool) -> Result<(), DemoError> {
        self.service.begin_tic();
        let game = &self.game;
        if !paused && let Some(time) = game.level_time.get() {
            let buttons = game.commands.borrow()[0].buttons;
            let change = u64::from(game.random.get()) + u64::from(buttons);
            game.state.set(game.state.get() + change);
            game.level_time.set(Some(time + 1));
        }
        // used by menus and pictures
        game.random.set(77);
        self.service.end_tic()
    }

    fn status(&mut self, action: PendingAction) -> Result<DemoStatus, DemoError> {
        self.game.action.set(action);
        self.service.update()
    }
}

#[test]
fn plays_all_tics_until_the_exit() {
    let mut test = Test::new(true);
    test.tic(false).unwrap();
    assert_eq!(test.status(PendingAction::None).unwrap(), DemoStatus::Active);
    test.tic(false).unwrap();
    assert_eq!(test.status(PendingAction::ExitLevel).unwrap(), DemoStatus::Complete);
}

#[test]
fn a_demo_without_exit_ends_after_its_last_tic() {
    let mut test = Test::new(false);
    test.tic(false).unwrap();
    test.tic(false).unwrap();
    assert_eq!(test.status(PendingAction::None).unwrap(), DemoStatus::Complete);
}

#[test]
fn waits_for_the_level_and_during_pauses() {
    let mut test = Test::new(false);
    test.game.level_time.set(None);
    assert_eq!(test.status(PendingAction::AbandonGame).unwrap(), DemoStatus::ActionPending);
    test.tic(false).unwrap();
    test.game.level_time.set(Some(0));
    test.tic(true).unwrap();
    test.tic(false).unwrap();
    test.tic(true).unwrap();
    assert_eq!(test.status(PendingAction::None).unwrap(), DemoStatus::Active);
    test.tic(false).unwrap();
    assert_eq!(test.status(PendingAction::None).unwrap(), DemoStatus::Complete);
}

#[test]
fn goes_on_when_the_level_starts_again() {
    let mut test = Test::new(false);
    test.tic(false).unwrap();
    assert_eq!(test.status(PendingAction::Continue).unwrap(), DemoStatus::ActionPending);
    test.game.level_time.set(Some(0));
    test.tic(false).unwrap();
}

#[test]
fn reports_the_first_tic_which_differs() {
    let mut test = Test::new(true);
    test.tic(false).unwrap();
    test.game.state.set(12); // a cheat
    let error = test.tic(false).unwrap_err();
    assert!(matches!(error, DemoError::Differs { tic: 2, expected: 33, actual: 34 }));
    assert_eq!(
        error.to_string(),
        "The game differs from the demo in tic 2: \
         the checksum is 0000000000000022 instead of 0000000000000021"
    );
}

#[test]
fn the_level_must_end_at_the_same_time() {
    let mut test = Test::new(true);
    test.tic(false).unwrap();
    let error = test.status(PendingAction::ExitLevel).unwrap_err();
    assert!(matches!(error, DemoError::ExitedEarly { tic: 1 }));
    test.game.action.set(PendingAction::None);
    test.tic(false).unwrap();
    let error = test.status(PendingAction::None).unwrap_err();
    assert!(matches!(error, DemoError::NotExited { tic: 2 }));
}

#[test]
fn another_game_ends_the_playback() {
    let mut test = Test::new(true);
    test.tic(false).unwrap();
    assert_eq!(test.status(PendingAction::AbandonGame).unwrap(), DemoStatus::Abandoned);
}
