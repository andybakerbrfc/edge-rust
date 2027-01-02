//! Unit tests for `src/service/script_builder.rs`.

use edge_core::domain::{
    ArmourKind, Condition, ConditionKind, OnDeath, OnHeight, RadScript, RadScriptAction,
    RadScriptState, ThingReference,
};
use edge_parse::domain::Strictness;
use edge_rts::domain::RadScriptBlock;

use crate::common::{error, parse, trigger, trigger_error};

fn script(start: &str) -> RadScript {
    let text = format!("START_MAP A\n{start}\nEND_RADIUS_TRIGGER\nEND_MAP");
    let mut file = parse(&text, Strictness::Silent).unwrap();
    let RadScriptBlock::Map(map) = file.blocks.remove(0) else { panic!() };
    map.scripts.into_iter().next().unwrap()
}

#[test]
fn a_radius_is_a_square() {
    let expected = RadScript { x: 1.0, y: 2.0, radius_x: 3.0, radius_y: 3.0, ..RadScript::new() };
    assert_eq!(script("RADIUS_TRIGGER 1 2 3"), expected);
    let expected = RadScript { z: 15.0, radius_z: Some(5.0), ..expected };
    assert_eq!(script("RADIUS_TRIGGER 1 2 3 10 20"), expected);
}

#[test]
fn a_rectangle_has_two_corners() {
    let expected = RadScript { x: 2.0, y: 4.0, radius_x: 1.0, radius_y: 2.0, ..RadScript::new() };
    assert_eq!(script("RECT_TRIGGER 1 2 3 6"), expected);
    assert_eq!(script("RECT_TRIGGER 3 2 1 6"), expected);
    let message = "RECT_TRIGGER: bad X range 3.0 to 1.0";
    assert_eq!(error("START_MAP A\nRECT_TRIGGER 3 2 1 6"), message);
    // Its heights can be wrong by 1.
    let text = "START_MAP A\nRECT_TRIGGER 1 2 3 6 1 0\nEND_RADIUS_TRIGGER\nEND_MAP";
    assert!(parse(text, Strictness::Strict).is_ok());
}

#[test]
fn properties_are_stored() {
    let script = trigger(
        "NAME x\nTAG 5\nWHEN_PLAYER_NUM 2\nNET_MODE ABSOLUTE\nTAGGED_REPEATABLE 3 2T\nTAGGED_USE
        TAGGED_INDEPENDENT\nTAGGED_IMMEDIATE\nTAGGED_DISABLED\nTAGGED_PLAYER_SPECIFIC",
    );
    let old = trigger("");
    assert_eq!(script, RadScript {
        name: Some("x".to_owned()),
        tag: 5,
        min_players: 2,
        repeat_count: Some(3),
        repeat_delay: 2,
        tagged_use: true,
        tagged_independent: true,
        tagged_immediate: true,
        tagged_disabled: true,
        ..old
    });
}

#[test]
fn a_script_can_be_repeated_for_ever() {
    let script = trigger("TAGGED_REPEATABLE");
    assert_eq!((script.repeat_count, script.repeat_delay), (Some(0), 1));
}

#[test]
fn several_conditions_are_possible() {
    let script = trigger(
        "ONDEATH IMP\nONDEATH 3001 2\nONHEIGHT 1 2\nONCEILINGHEIGHT 1 2 7
        ONCONDITION NOT_GREEN_ARMOUR(5)\nONCONDITION SHOTGUN",
    );
    assert_eq!(script.on_death, [
        OnDeath { thing: ThingReference::Name("IMP".to_owned()), threshold: 0 },
        OnDeath { thing: ThingReference::Number(3001), threshold: 2 },
    ]);
    assert_eq!(script.on_height, [
        OnHeight { is_ceiling: false, low: 1.0, high: 2.0, sector: -1 },
        OnHeight { is_ceiling: true, low: 1.0, high: 2.0, sector: 7 },
    ]);
    let armour = ConditionKind::Armour(Some(ArmourKind::Green));
    let weapon = ConditionKind::Weapon("SHOTGUN".to_owned());
    assert_eq!(script.conditions, [
        Condition { negate: true, kind: armour, amount: 5.0 },
        Condition { negate: false, kind: weapon, amount: 1.0 },
    ]);
}

#[test]
fn the_last_path_is_the_first_one() {
    assert_eq!(trigger("TAGGED_PATH a\nTAGGED_PATH b").next_in_path, ["b", "a"]);
}

#[test]
fn waits_and_labels_belong_to_the_next_action() {
    let state = |tics, action, label: Option<&str>| {
        let label = label.map(str::to_owned);
        RadScriptState { tics, action, label }
    };
    let sleep = || Some(RadScriptAction::Sleep);
    assert_eq!(trigger("WAIT 1T\nWAIT 2T\nSLEEP\nSLEEP").states, [
        state(3, sleep(), None),
        state(0, sleep(), None),
    ]);
    // A label after a wait needs its own state.
    assert_eq!(trigger("WAIT 1T\nLABEL a\nWAIT 2T\nSLEEP").states, [
        state(1, None, None),
        state(2, sleep(), Some("a")),
    ]);
    // At the end, there is no next action.
    assert_eq!(trigger("LABEL a").states, [state(0, None, Some("a"))]);
}

#[test]
fn mistakes_are_found() {
    for (lines, message) in [
        ("NAME a\nNAME b", "Script already has a name: 'a'"),
        ("TAG 1\nTAG 2", "Script already has a tag: '1'"),
        ("WHEN_PLAYER_NUM 3 2", "WHEN_PLAYER_NUM: Illegal range: 3..2"),
        ("TAGGED_REPEATABLE\nTAGGED_REPEATABLE", "TAGGED_REPEATABLE: can only be used once."),
        ("PATH_EVENT a\nPATH_EVENT b", "PATH_EVENT: Can only be used once per trigger."),
        ("ONHEIGHT 2 1", "ONHEIGHT: bad height range 2.0..1.0"),
        ("LABEL a\nLABEL b", "State already has a label: 'a'"),
        ("WAIT 0", "WAIT: Invalid time: 0"),
    ] {
        assert_eq!(trigger_error(lines), message);
    }
}
