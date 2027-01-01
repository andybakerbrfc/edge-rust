use edge_core::domain::{Colour, MobjAppearance, MobjEvent, Position, State, StateId};

use crate::domain::RobjState;
use crate::domain::model_change::{continues_model, model_progress};

/// A render object: what is needed to draw a map object.
///
/// It is created and changed only by the events of the simulation, see
/// [`Robj::apply`].
#[derive(Clone, Debug, PartialEq)]
pub struct Robj {
    /// The values which the simulation has too.
    pub appearance: MobjAppearance,

    // ---- Used only by the renderer ----
    pub model_skin: i32,
    /// The frame of a model changes gradually, starting from that of this state
    /// (`mobj_t::model_last_frame`).
    pub last_model_state: Option<StateId>,
    pub light: LightState,
    /// position interpolation
    pub interpolation: Option<Interpolation>,
    /// Only used if a player controls the object.
    pub view: ViewEffects,
}

/// Temporary effects on the view of a player (part of `player_t`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewEffects {
    /// Kick offset for vertangle (in mobj_t)
    pub kick_offset: f32,
    /// So gun flashes light up the screen.
    pub extra_light: i32,
    /// The name of a colourmap.
    ///
    /// -AJA- 1999/07/10: changed for colmap.ddf.
    pub effect_colourmap: Option<String>,
    /// tics remaining, maxed to EFFECT_MAX_TIME
    pub effect_tics: i32,
}

/// The dynamic light of an object (`dlight_state_t`).
///
/// The shader of the C++ version is not here yet.  The renderer creates it when it
/// needs it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LightState {
    /// radius
    pub radius: f32,
    /// target radius
    pub target: f32,
    pub colour: Option<Colour>,
}

/// A movement which is shown over several tics.
#[derive(Clone, Debug, PartialEq)]
pub struct Interpolation {
    /// `lerp_from`
    pub from: Position,
    /// The number of tics since the movement (`lerp_pos`), from 1.
    pub tic: i32,
    /// The length of the movement (`lerp_num`).
    pub tics: i32,
}

impl Robj {
    pub fn new(appearance: MobjAppearance) -> Robj {
        Robj {
            appearance,
            model_skin: 1,
            last_model_state: None,
            light: LightState::default(),
            interpolation: None,
            view: ViewEffects::default(),
        }
    }

    /// Follows a change in the simulation.  `states` are those of the definitions.
    ///
    /// `Created` and `Removed` have no effect here, see
    /// [`RobjStore::apply`](crate::domain::RobjStore::apply).
    pub fn apply(&mut self, event: &MobjEvent, states: &[State]) {
        let appearance = &mut self.appearance;
        match *event {
            MobjEvent::Created(_) | MobjEvent::Removed => {}
            MobjEvent::Ticked => self.tick(),
            MobjEvent::Moved { position, subsector } => {
                appearance.position = position;
                appearance.subsector = subsector;
            }
            MobjEvent::ZChanged(z) => appearance.position.z = z,
            MobjEvent::MovedSmoothly { from, tics } => {
                self.interpolation = Some(Interpolation { from, tic: 1, tics });
            }
            MobjEvent::Turned { angle, vertical_angle } => {
                appearance.angle = angle;
                appearance.vertical_angle = vertical_angle;
            }
            MobjEvent::SizeChanged { radius, height } => {
                appearance.radius = radius;
                appearance.height = height;
            }
            MobjEvent::SpaceChanged { floor, ceiling } => {
                appearance.floor = floor;
                appearance.ceiling = ceiling;
            }
            MobjEvent::StateEntered { state, tics } => {
                // model interpolation stuff
                let old = appearance.state;
                self.last_model_state = old.filter(|&old| continues_model(states, old, state));
                appearance.state = Some(state);
                appearance.tics = tics;
            }
            MobjEvent::TicsChanged(tics) => appearance.tics = tics,
            MobjEvent::FlagsChanged(flags) => appearance.flags = flags,
            MobjEvent::VisibilityChanged(visibility) => appearance.visibility = visibility,
            MobjEvent::TypeChanged(thing_type) => {
                appearance.thing_type = thing_type;
                self.last_model_state = None;
            }
            MobjEvent::PlayerChanged(player) => appearance.player = player,
            MobjEvent::SideChanged(side) => appearance.side = side,
            MobjEvent::SkinChanged(skin) => self.model_skin = skin,
            MobjEvent::LightSet(radius) => {
                self.light.radius = radius;
                self.light.target = radius;
            }
            MobjEvent::LightFaded(radius) => self.light.target = radius,
            MobjEvent::LightColoured(colour) => self.light.colour = colour,
            MobjEvent::ViewKicked(kick) => self.view.kick_offset = kick,
            MobjEvent::ExtraLightChanged(light) => self.view.extra_light = light,
            MobjEvent::EffectColourmapChanged(ref name) => {
                self.view.effect_colourmap = name.clone();
            }
            MobjEvent::EffectTicsChanged(tics) => self.view.effect_tics = tics,
        }
    }

    /// Part of `P_MobjThinker`, and of `P_PlayerThink` for the view.
    ///
    /// Players think before all objects, so a kick is already weaker when it is drawn
    /// for the first time, as in C++.
    fn tick(&mut self) {
        self.view.kick_offset /= 1.6;
        self.light.radius = (15.0 * self.light.radius + self.light.target) / 16.0;

        // position interpolation
        if let Some(interpolation) = &mut self.interpolation {
            interpolation.tic += 1;
            if interpolation.tic >= interpolation.tics {
                self.interpolation = None;
            }
        }
    }

    /// What a savegame needs of it.
    pub fn state(&self) -> RobjState {
        RobjState { model_skin: self.model_skin, light: self.light.clone() }
    }

    /// Goes back to the state of a savegame.
    pub fn restore(&mut self, state: &RobjState) {
        self.model_skin = state.model_skin;
        self.light = state.light.clone();
        self.last_model_state = None;
        self.interpolation = None;
        self.view = ViewEffects::default();
    }

    /// Where to draw the object (part of `RGL_WalkThing`).
    pub fn visible_position(&self) -> Position {
        let to = self.appearance.position;
        // position interpolation
        let Some(Interpolation { from, tic, tics }) = self.interpolation else { return to };
        let along = tic as f32 / tics as f32;
        Position {
            x: from.x + (to.x - from.x) * along,
            y: from.y + (to.y - from.y) * along,
            z: from.z + (to.z - from.z) * along,
        }
    }

    /// How far the model has changed from the frame of `last_model_state` to the
    /// current one, from 0 to 1 (part of `RGL_DrawModel`).
    pub fn model_progress(&self, states: &[State]) -> f32 {
        model_progress(states, self.last_model_state, self.appearance.state, self.appearance.tics)
    }
}
