//! Unit tests for `src/domain/line.rs`.

use edge_core::domain::{GameEvent, LineEvent, LineTypeId, MapLineFlags, SurfaceEvent, WallPart};
use edge_playsim::domain::{SliderDirection, SliderMove};

use crate::common::{flat, line};

fn line_events(events: Vec<GameEvent>) -> Vec<LineEvent> {
    let only_line = |event| match event {
        GameEvent::Line { event, .. } => Some(event),
        _ => None,
    };
    events.into_iter().filter_map(only_line).collect()
}

#[test]
fn flags_create_an_event_only_if_they_can_be_seen() {
    let mut line = line(3);
    let mut events = Vec::new();
    line.set_flags(MapLineFlags::BLOCKING, &mut events);
    assert_eq!(events, []);
    assert_eq!(line.flags(), MapLineFlags::BLOCKING);

    line.set_flags(MapLineFlags::BLOCKING.and(MapLineFlags::MIRROR), &mut events);
    assert_eq!(line_events(events), [LineEvent::FlagsChanged(MapLineFlags::MIRROR)]);
}

#[test]
fn a_switch_changes_its_texture() {
    let mut line = line(3);
    let mut events = Vec::new();
    let change = SurfaceEvent::ImageChanged(Some(flat("SW2BRN1")));
    line.change_surface(0, WallPart::Middle, change.clone(), &mut events);
    let expected = LineEvent::SurfaceChanged { side: 0, part: WallPart::Middle, change };
    assert_eq!(line_events(events), [expected]);
}

#[test]
fn a_sliding_door_opens_and_closes() {
    let mut line = line(3);
    let mut events = Vec::new();
    let door = LineTypeId(5);
    let slider = SliderMove {
        line_type: door,
        target: 64.0,
        line_length: 64.0,
        direction: SliderDirection::Opening,
        waited: 0,
        sound_started: false,
        final_open: false,
    };
    line.start_slider(slider, &mut events);
    line.set_opening(4.0, &mut events);
    line.slider_mut().unwrap().direction = SliderDirection::Waiting;
    line.stop_slider(&mut events);
    assert_eq!(line.slider(), None);
    assert_eq!(
        line_events(events),
        [LineEvent::SlidingDoorChanged(Some(door)), LineEvent::Opened(4.0), LineEvent::Opened(0.0)]
    );
}

#[test]
fn each_part_scrolls_with_its_own_speed() {
    let mut line = line(3);
    line.scroll[1].bottom = [2.0, 0.0];
    let mut events = Vec::new();
    line.scroll_surfaces(&mut events);
    line.scroll_surfaces(&mut events);
    assert_eq!(events.len(), 2);
    let side = line.appearance().sides[1].as_ref().unwrap();
    assert_eq!((side.top.offset, side.bottom.offset), ([0.0, 0.0], [4.0, 0.0]));
}
