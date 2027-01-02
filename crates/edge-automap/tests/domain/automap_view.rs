//! Unit tests for `src/domain/automap_view.rs`.

use edge_automap::domain::AutomapView;
use edge_bsp::domain::{Bounds, Point};

const BOUNDS: Bounds = Bounds { left: -1000.0, bottom: 0.0, right: 1000.0, top: 400.0 };

fn view() -> AutomapView {
    let mut view = AutomapView::new(&BOUNDS);
    view.show(&BOUNDS);
    view
}

#[test]
fn panning_stops_at_the_border() {
    let mut view = view();
    view.set_panning(Point::new(600.0, -150.0));
    view.tick(&BOUNDS);
    assert_eq!(view.centre(), Point::new(0.0, 200.0), "it still follows the player");
    view.options.follow = false;
    view.tick(&BOUNDS);
    assert_eq!(view.centre(), Point::new(600.0, 50.0));
    view.tick(&BOUNDS);
    assert_eq!(view.centre(), Point::new(1000.0, 0.0));
}

#[test]
fn zooming_has_limits() {
    let mut view = view();
    view.change_scale(1000.0);
    assert_eq!(view.scale(), 200.0);
    view.set_zooming(Some(0.001));
    view.tick(&BOUNDS);
    assert_eq!(view.scale(), 1.0);
}

#[test]
fn hiding_keeps_the_place_and_stopping_does_not() {
    let mut view = view();
    view.follow(Point::new(8.0, 9.0));
    view.hide();
    view.show(&BOUNDS);
    assert_eq!(view.centre(), Point::new(8.0, 9.0));
    view.stop();
    assert!(!view.is_active());
    view.show(&BOUNDS);
    assert_eq!(view.centre(), Point::new(0.0, 200.0));
}

/// The last place is number 28 in `docs/observed-bugs.md`.
#[test]
fn the_tenth_mark_replaces_the_first_one() {
    let mut view = view();
    for i in 0..10 {
        view.follow(Point::new(i as f32, 0.0));
        assert_eq!(view.add_mark(), i % 9);
    }
    assert_eq!(view.marks().count(), 9);
    assert_eq!(view.marks().next(), Some((0, Point::new(9.0, 0.0))));
    view.clear_marks();
    view.follow(Point::new(-777.0, 0.0));
    view.add_mark();
    assert_eq!(view.marks().count(), 0);
}

#[test]
fn the_cheat_has_three_steps() {
    let mut view = view();
    let mut step = || {
        view.cheat();
        (view.options.walls, view.options.things, view.is_cheating())
    };
    assert_eq!(step(), (true, false, true));
    assert_eq!(step(), (true, true, true));
    assert_eq!(step(), (false, false, false));
}
