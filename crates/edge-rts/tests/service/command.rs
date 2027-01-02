//! Unit tests for `src/service/command.rs`.

use edge_core::domain::{LabelOffset, RadScriptAction, ThingReference, WhenAppear};

use crate::common::{action, trigger, trigger_error};

/// The time before the action of a script which waits.
fn time(text: &str) -> i32 {
    trigger(&format!("WAIT {text}\nSLEEP")).states[0].tics
}

#[test]
fn integers_are_decimal() {
    assert_eq!(trigger("TAG -12").tag, -12);
    assert_eq!(trigger("TAG 010").tag, 10);
    // As in C++, no digits at all are 0.
    assert_eq!(trigger("TAG -").tag, 0);
    for wrong in ["5x", "+5", "0x10", "1.5"] {
        let message = format!("Parameter '{wrong}' is not of numeric type.");
        assert_eq!(trigger_error(&format!("TAG {wrong}")), message);
    }
    assert_eq!(trigger_error("TAG 5%"), "Parameter '5%' should not be a percentage.");
}

#[test]
fn times_are_seconds_or_tics() {
    assert_eq!((time("2"), time("5T"), time("5t"), time("MaxT")), (70, 5, 5, i32::MAX));
    // rounded to the nearest one
    assert_eq!((time("0.1"), time("0.05")), (4, 2));
}

#[test]
fn a_bad_time_leaves_the_usual_one() {
    let RadScriptAction::ExitLevel { tics, .. } = action("EXITLEVEL x") else { panic!() };
    assert_eq!(tics, 10);
}

#[test]
fn percentages_need_their_sign() {
    let chance = |text: &str| match action(&format!("JUMP A {text}")) {
        RadScriptAction::Jump { chance, .. } => chance,
        other => panic!("{other:?}"),
    };
    assert_eq!((chance("50%"), chance("100%")), (0.5, 1.0));
    assert_eq!(trigger_error("JUMP A 50"), "Parameter '50' is not of percent type.");
    assert_eq!(trigger_error("JUMP A 101%"), "Percentage out of range: 101%");
}

#[test]
fn things_are_names_or_numbers() {
    let thing = |text: &str| trigger(&format!("ONDEATH {text}")).on_death.remove(0).thing;
    assert_eq!(thing("IMP"), ThingReference::Name("IMP".to_owned()));
    assert_eq!(thing("3001"), ThingReference::Number(3001));
    // This is only special for some commands.
    assert_eq!(thing("ANY"), ThingReference::Name("ANY".to_owned()));
}

#[test]
fn a_label_can_have_a_number() {
    let label = |text: &str| trigger(&format!("PATH_EVENT {text}")).path_event;
    let expected = |offset| Some(LabelOffset { label: "A".to_owned(), offset });
    assert_eq!((label("A"), label("A:1"), label("A:3")), (expected(0), expected(0), expected(2)));
    assert_eq!(trigger_error("PATH_EVENT :3"), "PATH_EVENT: Bad label ':3'.");
}

#[test]
fn skills_and_modes_are_like_in_ddf() {
    assert_eq!(trigger("WHEN_APPEAR SP").appear, WhenAppear::SINGLE.and(WhenAppear::SKILL_BITS));
    assert_eq!(trigger_error("WHEN_APPEAR 1-9"), "Bad range in WHEN_APPEAR value: 1-9");
}

#[test]
fn a_mistake_names_the_line() {
    let text = "Goto_Map E1M1 FOO";
    assert_eq!(trigger_error(text), "Goto_Map: unknown flag 'FOO'.");
}
