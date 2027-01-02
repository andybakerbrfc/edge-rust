//! Unit tests for `src/service/appending_boom_service.rs`.

use edge_boom::service::{AppendingBoomService, BoomService};
use edge_core::domain::{Animation, AnimationKind, Switch};

/// A name with zeros at the end.
fn boom_name(name: &str) -> [u8; 9] {
    let mut bytes = [0; 9];
    bytes[..name.len()].copy_from_slice(name.as_bytes());
    bytes
}

/// A record of `ANIMATED`.
fn animated(kind: u8, first: &str, last: &str, speed: u32) -> Vec<u8> {
    [&[kind][..], &boom_name(last), &boom_name(first), &speed.to_le_bytes()].concat()
}

/// A record of `SWITCHES`.
fn switches(off: &str, on: &str, version: u16) -> Vec<u8> {
    [&boom_name(off)[..], &boom_name(on), &version.to_le_bytes()].concat()
}

fn animations_in(lump: &[u8]) -> Vec<Animation> {
    let mut animations = Vec::new();
    AppendingBoomService.add_animations(lump, &mut animations);
    animations
}

fn switches_in(lump: &[u8]) -> Vec<Switch> {
    let mut switches = Vec::new();
    AppendingBoomService.add_switches(lump, &mut switches);
    switches
}

#[test]
fn an_animation_has_a_kind_two_names_and_a_speed() {
    let data = [animated(0, "NUKAGE1", "NUKAGE3", 8), animated(1, "FIRE1", "FIRE2", 300)].concat();
    let nukage = Animation {
        name: "BOOM_ANIM".to_owned(),
        kind: AnimationKind::Flat,
        sequence: Vec::new(),
        first: "NUKAGE1".to_owned(),
        last: "NUKAGE3".to_owned(),
        speed: 8,
    };
    let fire = Animation {
        kind: AnimationKind::Texture,
        first: "FIRE1".to_owned(),
        last: "FIRE2".to_owned(),
        speed: 300,
        ..nukage.clone()
    };
    assert_eq!(animations_in(&data), [nukage, fire]);
}

#[test]
fn an_animation_lasts_at_least_one_tic() {
    assert_eq!(animations_in(&animated(0, "A", "B", 0))[0].speed, 1);
    // Only the lower 16 bits are used.
    assert_eq!(animations_in(&animated(0, "A", "B", 0x10005))[0].speed, 5);
}

#[test]
fn only_the_last_name_of_an_animation_can_have_nine_characters() {
    let list = animations_in(&animated(0, "ABCDEFGHI", "JKLMNOPQR", 8));
    assert_eq!((list[0].first.as_str(), list[0].last.as_str()), ("ABCDEFGH", "JKLMNOPQR"));
}

#[test]
fn a_switch_has_two_names() {
    let list = switches_in(&switches("SW1BRCOM", "SW2BRCOM", 1));
    assert_eq!(list, [Switch {
        off_texture: "SW1BRCOM".to_owned(),
        on_texture: "SW2BRCOM".to_owned(),
        ..Switch::new("BOOM_SWITCH".to_owned())
    }]);
}

#[test]
fn records_without_a_name_are_ignored() {
    let data = [animated(0, "", "B", 8), animated(0, "A", "", 8), animated(0, "C", "D", 8)];
    let list = animations_in(&data.concat());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].first, "C");

    let data = [switches("", "B", 1), switches("A", "", 1), switches("C", "D", 3)];
    let list = switches_in(&data.concat());
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].off_texture, "C");
}

#[test]
fn reading_stops_at_the_end_marker() {
    let data = [animated(0, "A", "B", 8), animated(0xFF, "C", "D", 8), animated(0, "E", "F", 8)];
    assert_eq!(animations_in(&data.concat()).len(), 1);

    let data = [switches("A", "B", 1), switches("C", "D", 0), switches("E", "F", 1)];
    assert_eq!(switches_in(&data.concat()).len(), 1);
}

#[test]
fn an_incomplete_record_is_ignored() {
    // Many lumps end with a single 0xFF.
    let data = [animated(0, "A", "B", 8), vec![0xFF]].concat();
    assert_eq!(animations_in(&data).len(), 1);
    assert_eq!(animations_in(&data[..22]), []);
    assert_eq!(switches_in(&switches("A", "B", 1)[..19]), []);
    assert_eq!(animations_in(&[]), []);
}

#[test]
fn definitions_are_added_at_the_end_and_never_replace_others() {
    let mut animations = vec![Animation::new("BOOM_ANIM".to_owned())];
    let lump = [animated(0, "A", "B", 8), animated(0, "C", "D", 8)].concat();
    AppendingBoomService.add_animations(&lump, &mut animations);
    AppendingBoomService.add_animations(&lump, &mut animations);
    let first: Vec<_> = animations.iter().map(|a| a.first.as_str()).collect();
    assert_eq!(first, ["", "A", "C", "A", "C"]);

    let mut list = vec![Switch::new("BOOM_SWITCH".to_owned())];
    AppendingBoomService.add_switches(&switches("A", "B", 1), &mut list);
    let off: Vec<_> = list.iter().map(|s| s.off_texture.as_str()).collect();
    assert_eq!(off, ["", "A"]);
}
