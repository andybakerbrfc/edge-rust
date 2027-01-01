//! Unit tests for `src/service/state_reader.rs`.

use edge_core::domain::{
    Action, Become, Definitions, LabelOffset, ModelFrame, State, StateGraphic, StateId, ThingAction,
};
use edge_ddf::domain::DefKind;

use crate::common::{apply_error, load};

fn states(fields: &str) -> Vec<State> {
    load(&[(DefKind::Things, &format!("[A] {fields}"))]).states
}

/// The next state of each one.
fn next(definitions: &Definitions) -> Vec<Option<usize>> {
    definitions.states.iter().map(|state| state.next.map(|StateId(i)| i)).collect()
}

fn error(state: &str) -> String {
    apply_error(DefKind::Things, &format!("[A] STATES(IDLE)={state};"))
}

#[test]
fn a_state_has_a_graphic_a_time_a_brightness_and_an_action() {
    let list = states("STATES(IDLE)=POSS:B:10:LIT99:LOOKOUT;");
    assert_eq!(list, [State {
        graphic: StateGraphic::Sprite { name: Some("POSS".to_owned()), frame: 1 },
        bright: 255,
        is_weapon: false,
        tics: 10,
        label: Some("IDLE".to_owned()),
        action: Some(Action::Thing(ThingAction::StandardLook)),
        next: Some(StateId(0)),
        jump: None,
    }]);
}

#[test]
fn a_graphic_can_be_a_model() {
    let list = states("STATES(IDLE)=POSS:@3:1:NORMAL:NOTHING,NULL:@run2:1:NORMAL:NOTHING;");
    let name = Some("POSS".to_owned());
    assert_eq!(list[0].graphic, StateGraphic::Model { name, frame: ModelFrame::Number(2) });
    let frame = ModelFrame::Name("RUN2".to_owned());
    assert_eq!(list[1].graphic, StateGraphic::Model { name: None, frame });
    assert_eq!(list[0].action, None);
}

#[test]
fn states_follow_each_other_until_a_redirector() {
    let text = "[A] STATES(IDLE)=POSS:A:1:NORMAL:NOTHING,POSS:B:1:NORMAL:NOTHING;
        STATES(DEATH)=POSS:C:1:NORMAL:NOTHING;
        STATES(PAIN)=POSS:D:1:NORMAL:NOTHING,#IDLE:2;
        STATES(FOO)=POSS:E:1:NORMAL:NOTHING,#REMOVE;";
    let definitions = load(&[(DefKind::Things, text)]);
    // The last state of IDLE goes back to its start, and that of DEATH is removed.
    assert_eq!(next(&definitions), [Some(1), Some(0), None, Some(1), None]);
    let thing = &definitions.things[0];
    assert_eq!(thing.pain_state, Some(StateId(3)));
    assert_eq!(thing.states.ranges, [(StateId(0), StateId(4))]);
}

#[test]
fn the_spawn_states_replace_missing_idle_states() {
    let text = "[A] STATES(SPAWN)=POSS:A:1:NORMAL:NOTHING;";
    assert_eq!(next(&load(&[(DefKind::Things, text)])), [Some(0)]);
}

#[test]
fn a_new_range_can_use_the_labels_of_the_template() {
    let text = "[A] STATES(IDLE)=POSS:A:1:NORMAL:NOTHING;
        [B] TEMPLATE=A; STATES(PAIN)=POSS:B:1:NORMAL:NOTHING;";
    let definitions = load(&[(DefKind::Things, text)]);
    assert_eq!(next(&definitions), [Some(0), Some(0)]);
    let thing = &definitions.things[1];
    assert_eq!((thing.idle_state, thing.pain_state), (Some(StateId(0)), Some(StateId(1))));
    assert_eq!(thing.states.ranges.len(), 2);
}

#[test]
fn a_jump_has_a_target_and_a_chance() {
    let list = states(
        "STATES(IDLE)=POSS:A:1:NORMAL:JUMP(IDLE:2,50%),POSS:B:1:NORMAL:JUMP(IDLE);",
    );
    assert_eq!(list[0].action, Some(Action::Thing(ThingAction::Jump(Some(0.5)))));
    assert_eq!(list[0].jump, Some(StateId(1)));
    assert_eq!(list[1].action, Some(Action::Thing(ThingAction::Jump(Some(1.0)))));
}

#[test]
fn a_thing_can_become_another_one() {
    let list = states("STATES(IDLE)=POSS:A:1:NORMAL:BECOME(IMP,CHASE:3);");
    let start = LabelOffset { label: "CHASE".to_owned(), offset: 2 };
    let become_imp = Become { thing: "IMP".to_owned(), start };
    assert_eq!(list[0].action, Some(Action::Thing(ThingAction::Become(Some(become_imp)))));
}

#[test]
fn malformed_states_are_errors() {
    for (state, message) in [
        ("POSS:A:1", "Bad state 'POSS:A:1'"),
        ("#REMOVE", "Redirector used without any states (`#REMOVE')"),
        ("POS:A:1:NORMAL:X", "DDF_MainLoadStates: Sprite names must be 4 characters long 'POS'."),
        ("POSS:1:1:NORMAL:X", "DDF_MainLoadStates: Illegal sprite frame: 1"),
        ("POSS:@0:1:NORMAL:X", "DDF_MainLoadStates: Illegal model frame: @0"),
        ("POSS:A:1:DARK:X", "DDF_MainLoadStates: Lighting is not BRIGHT or NORMAL"),
        ("POSS:A:1:NORMAL:X", "Unknown code pointer: X"),
        ("POSS:A:1:NORMAL:JUMP(X)", "Unknown label 'X' (object has no such frames)."),
        ("POSS:A:1:NORMAL:SET_SKIN(X)", "DDF_StateGetInteger: bad value: X"),
        ("POSS:A:1:NORMAL:BECOME(X,)", "DDF_StateGetBecome: missing label!"),
    ] {
        assert_eq!(error(state), message);
    }
}
