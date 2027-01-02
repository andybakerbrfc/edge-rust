//! Unit tests for `src/service/recording_demo_service.rs`.

use std::cell::{Cell, RefCell};
use std::io;
use std::rc::Rc;

use edge_demo::domain::{Demo, DemoHeader, DemoTic, TicCommand};
use edge_demo::port::{InboundGamePort, OutboundDemoPort, PendingAction};
use edge_demo::service::{DemoService, DemoStatus, RecordingDemoService};

use crate::common;

/// A game in which each tic only changes a few numbers.
struct Game {
    level_time: Cell<Option<i32>>,
    action: Cell<PendingAction>,
    random: Cell<u8>,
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
        // differs after the tic, as in the real game
        vec![TicCommand { buttons: self.0.random.get(), ..TicCommand::default() }]
    }

    fn effects_random(&self) -> u8 {
        self.0.random.get()
    }

    fn state_hash(&self) -> u64 {
        1000 + u64::from(self.0.random.get())
    }
}

/// Keeps the demo in memory.
#[derive(Clone, Default)]
struct MemoryAdapter(Rc<RefCell<Option<Demo>>>);

impl OutboundDemoPort for MemoryAdapter {
    fn write_header(&mut self, header: &DemoHeader) -> io::Result<()> {
        let demo = Demo { header: header.clone(), tics: Vec::new(), level_exited: false };
        assert!(self.0.replace(Some(demo)).is_none(), "the header was written twice");
        Ok(())
    }

    fn write_tic(&mut self, tic: &DemoTic) -> io::Result<()> {
        self.0.borrow_mut().as_mut().unwrap().tics.push(tic.clone());
        Ok(())
    }

    fn write_level_exit(&mut self) -> io::Result<()> {
        self.0.borrow_mut().as_mut().unwrap().level_exited = true;
        Ok(())
    }
}

struct Test {
    game: Rc<Game>,
    demo: MemoryAdapter,
    service: RecordingDemoService,
}

impl Test {
    fn new() -> Self {
        let game = Rc::new(Game {
            level_time: Cell::new(None),
            action: Cell::new(PendingAction::AbandonGame),
            random: Cell::new(10),
        });
        let demo = MemoryAdapter::default();
        let service = RecordingDemoService::new(
            Box::new(GameAdapter(game.clone())),
            Box::new(demo.clone()),
        );
        Self { game, demo, service }
    }

    /// A test in which the level has started.
    fn in_level() -> Self {
        let test = Self::new();
        test.game.action.set(PendingAction::None);
        test.game.level_time.set(Some(0));
        test
    }

    fn tic(&mut self, paused: bool) {
        self.service.begin_tic();
        self.game.random.set(self.game.random.get() + 1);
        if !paused {
            self.game.level_time.set(self.game.level_time.get().map(|time| time + 1));
        }
        self.service.end_tic().unwrap();
    }

    fn status(&mut self, action: PendingAction) -> DemoStatus {
        self.game.action.set(action);
        self.service.update().unwrap()
    }

    /// The state of the random numbers of all recorded tics.
    fn recorded(&self) -> Vec<u8> {
        let demo = self.demo.0.borrow();
        demo.iter().flat_map(|demo| &demo.tics).map(|tic| tic.effects_random).collect()
    }
}

#[test]
fn records_commands_before_and_the_checksum_after_the_tic() {
    let mut test = Test::in_level();
    test.tic(false);
    let demo = test.demo.0.borrow().clone().unwrap();
    assert_eq!(demo.header, common::header());
    let commands = vec![TicCommand { buttons: 10, ..TicCommand::default() }];
    assert_eq!(demo.tics, [DemoTic { effects_random: 10, commands, state_hash: 1011 }]);
}

#[test]
fn nothing_is_recorded_before_the_level() {
    let mut test = Test::new();
    // starting a game must not count as abandoning one
    assert_eq!(test.status(PendingAction::AbandonGame), DemoStatus::ActionPending);
    test.tic(false);
    assert_eq!(test.status(PendingAction::ExitLevel), DemoStatus::ActionPending);
    assert!(test.demo.0.borrow().is_none());
}

#[test]
fn paused_tics_are_left_out() {
    let mut test = Test::in_level();
    test.tic(true);
    assert!(test.demo.0.borrow().is_none());
    test.tic(false);
    test.tic(true);
    test.tic(false);
    assert_eq!(test.recorded(), [11, 13]);
}

#[test]
fn ends_when_the_level_is_exited() {
    let mut test = Test::in_level();
    test.tic(false);
    assert_eq!(test.status(PendingAction::None), DemoStatus::Active);
    assert!(!test.demo.0.borrow().as_ref().unwrap().level_exited);
    assert_eq!(test.status(PendingAction::ExitLevel), DemoStatus::Complete);
    assert!(test.demo.0.borrow().as_ref().unwrap().level_exited);
}

#[test]
fn goes_on_when_the_level_starts_again() {
    let mut test = Test::in_level();
    test.tic(false);
    assert_eq!(test.status(PendingAction::Continue), DemoStatus::ActionPending);
    test.game.level_time.set(Some(0));
    test.tic(false);
    assert_eq!(test.recorded(), [10, 11]);
}

#[test]
fn another_game_ends_the_recording_without_an_exit() {
    let mut test = Test::in_level();
    test.tic(false);
    assert_eq!(test.status(PendingAction::AbandonGame), DemoStatus::Abandoned);
    assert!(!test.demo.0.borrow().as_ref().unwrap().level_exited);
}
