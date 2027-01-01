//! Unit tests for `src/domain/robj.rs`.

use edge_core::domain::{
    Angle, ClassSet, Colour, MobjAppearance, MobjEvent, ModelFrame, Position, RenderFlags, State,
    StateGraphic, StateId, SubsectorId, ThingTypeId,
};
use edge_renderer::domain::{Robj, ViewEffects};

fn model(name: &str, tics: i32) -> State {
    State {
        graphic: StateGraphic::Model {
            name: Some(name.to_owned()),
            frame: ModelFrame::Number(0),
        },
        bright: 0,
        is_weapon: false,
        tics,
        label: None,
        action: None,
        next: None,
        jump: None,
    }
}

fn robj() -> Robj {
    Robj::new(MobjAppearance {
        thing_type: ThingTypeId(0),
        position: Position::default(),
        subsector: SubsectorId(0),
        angle: Angle::ZERO,
        vertical_angle: Angle::ZERO,
        radius: 16.0,
        height: 56.0,
        floor: 0.0,
        ceiling: 128.0,
        state: Some(StateId(0)),
        tics: 0,
        flags: RenderFlags::NONE,
        visibility: 1.0,
        player: None,
        side: ClassSet::EMPTY,
    })
}

fn moved(x: f32) -> MobjEvent {
    MobjEvent::Moved { position: Position::new(x, 0.0, 0.0), subsector: SubsectorId(0) }
}

fn entered(state: usize, tics: i32) -> MobjEvent {
    MobjEvent::StateEntered { state: StateId(state), tics }
}

#[test]
fn a_smooth_movement_is_shown_over_several_tics() {
    let mut robj = robj();
    robj.apply(&moved(8.0), &[]);
    robj.apply(&MobjEvent::MovedSmoothly { from: Position::default(), tics: 4 }, &[]);
    let mut visible = Vec::new();
    for _ in 0..5 {
        visible.push(robj.visible_position().x);
        robj.apply(&MobjEvent::Ticked, &[]);
    }
    assert_eq!(visible, [2.0, 4.0, 6.0, 8.0, 8.0]);
    assert_eq!(robj.interpolation, None);
}

#[test]
fn other_movements_are_shown_at_once() {
    let mut robj = robj();
    robj.apply(&moved(8.0), &[]);
    assert_eq!(robj.visible_position().x, 8.0);
}

#[test]
fn the_light_fades_to_its_target() {
    let mut robj = robj();
    robj.apply(&MobjEvent::LightSet(16.0), &[]);
    robj.apply(&MobjEvent::Ticked, &[]);
    assert_eq!(robj.light.radius, 16.0);

    robj.apply(&MobjEvent::LightFaded(32.0), &[]);
    assert_eq!(robj.light.radius, 16.0);
    robj.apply(&MobjEvent::Ticked, &[]);
    assert_eq!(robj.light.radius, 17.0);

    robj.apply(&MobjEvent::LightColoured(Some(Colour::WHITE)), &[]);
    assert_eq!(robj.light.colour, Some(Colour::WHITE));
}

#[test]
fn a_model_changes_gradually_to_the_next_frame() {
    let states = [model("IMP", 4), model("IMP", 4)];
    let mut robj = robj();
    robj.apply(&entered(1, 4), &states);
    assert_eq!(robj.last_model_state, Some(StateId(0)));
    assert_eq!(robj.model_progress(&states), 0.25);
    robj.apply(&MobjEvent::TicsChanged(1), &states);
    assert_eq!(robj.model_progress(&states), 1.0);
}

#[test]
fn another_model_or_a_short_state_appears_at_once() {
    let states = [model("IMP", 4), model("DEMON", 4), model("DEMON", 1), model("DEMON", -1)];
    let mut robj = robj();
    for state in 1..4 {
        robj.apply(&entered(state, states[state].tics), &states);
        assert_eq!(robj.last_model_state, None);
        assert_eq!(robj.model_progress(&states), 0.0);
    }
}

#[test]
fn a_kick_of_the_view_gets_weaker() {
    let mut robj = robj();
    robj.apply(&MobjEvent::ViewKicked(1.6), &[]);
    robj.apply(&MobjEvent::Ticked, &[]);
    assert_eq!(robj.view.kick_offset, 1.0);
    robj.apply(&MobjEvent::ViewKicked(0.0), &[]);
    assert_eq!(robj.view.kick_offset, 0.0);
}

#[test]
fn the_view_follows_its_effects() {
    let mut robj = robj();
    for event in [
        MobjEvent::ExtraLightChanged(2),
        MobjEvent::EffectColourmapChanged(Some("ALLGREEN".to_owned())),
        MobjEvent::EffectTicsChanged(40),
    ] {
        robj.apply(&event, &[]);
    }
    let expected = ViewEffects {
        kick_offset: 0.0,
        extra_light: 2,
        effect_colourmap: Some("ALLGREEN".to_owned()),
        effect_tics: 40,
    };
    assert_eq!(robj.view, expected);
}
