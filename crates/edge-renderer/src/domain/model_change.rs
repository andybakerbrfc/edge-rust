//! The gradual change of a model from one frame to the next.  Objects and weapons do
//! this in the same way.

use edge_core::domain::{State, StateGraphic, StateId};

/// Both states show the same model, and the new one lasts long enough for a gradual
/// change (part of `P_SetMobjState` and `P_SetPsprite`).
pub(crate) fn continues_model(states: &[State], old: StateId, new: StateId) -> bool {
    let (old, new) = (&states[old.0], &states[new.0]);
    match (&old.graphic, &new.graphic) {
        (StateGraphic::Model { name: old, .. }, StateGraphic::Model { name, .. }) => {
            old == name && new.tics > 1
        }
        _ => false,
    }
}

/// How far the model has changed from the frame of `last` to the one of `current`,
/// from 0 to 1.  `tics` is the number of tics left in this state.
pub(crate) fn model_progress(
    states: &[State],
    last: Option<StateId>,
    current: Option<StateId>,
    tics: i32,
) -> f32 {
    match (last, current) {
        (Some(_), Some(state)) => {
            let total = states[state.0].tics;
            let progress = (total - tics + 1) as f32 / total as f32;
            progress.clamp(0.0, 1.0)
        }
        _ => 0.0,
    }
}
