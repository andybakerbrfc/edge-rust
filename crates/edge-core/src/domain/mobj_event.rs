use crate::domain::flag_set::flag_set;
use crate::domain::{Angle, ClassSet, Colour, PlayerId, Position, StateId, SubsectorId, ThingTypeId};

/// A change of a map object which can be seen.
///
/// The values are always the new ones, not differences.
#[derive(Clone, Debug, PartialEq)]
pub enum MobjEvent {
    /// It exists from now on.  This is always the first event of an object.
    Created(MobjAppearance),
    /// It is gone.  This is always the last event of an object.  Its sounds can
    /// continue, see [`SoundEvent::Stopped`](crate::domain::SoundEvent).
    Removed,
    /// It starts to think, once in each tic.  Gradual changes of its light and its
    /// position advance by one step.
    Ticked,
    /// It was linked into a subsector.  This is also sent if the position is the
    /// same, because the object becomes the first one of the subsector.
    Moved { position: Position, subsector: SubsectorId },
    /// Only its height on the map changed.  It was not linked again.
    ZChanged(f32),
    /// Show the last movement gradually, from this position.  Comes after `Moved`.
    /// `tics` is at least 2.
    MovedSmoothly { from: Position, tics: i32 },
    Turned { angle: Angle, vertical_angle: Angle },
    SizeChanged { radius: f32, height: f32 },
    /// The space between the floor and the ceiling has changed.
    SpaceChanged { floor: f32, ceiling: f32 },
    StateEntered { state: StateId, tics: i32 },
    /// The number of tics left in the same state.
    TicsChanged(i32),
    FlagsChanged(RenderFlags),
    VisibilityChanged(f32),
    /// It became another type of thing (action `BECOME`).
    TypeChanged(ThingTypeId),
    PlayerChanged(Option<PlayerId>),
    /// It belongs to other groups.  Objects of the same group are friends.
    SideChanged(ClassSet),
    SkinChanged(i32),
    /// The dynamic light has this radius.
    LightSet(f32),
    /// The radius of the dynamic light changes gradually to this one.
    LightFaded(f32),
    LightColoured(Option<Colour>),

    // ---- The view of a player who controls this object ----
    /// A shot moves the view up or down.  Afterwards, it goes back gradually with each
    /// `Ticked`.
    ViewKicked(f32),
    /// So gun flashes light up the screen.
    ExtraLightChanged(i32),
    /// The name of a colourmap for the whole view.
    ///
    /// -AJA- 1999/07/10: changed for colmap.ddf.
    EffectColourmapChanged(Option<String>),
    /// tics remaining, maxed to EFFECT_MAX_TIME
    EffectTicsChanged(i32),
}

/// Everything that both the simulation and the renderer know about a map object.
#[derive(Clone, Debug, PartialEq)]
pub struct MobjAppearance {
    pub thing_type: ThingTypeId,
    pub position: Position,
    pub subsector: SubsectorId,
    pub angle: Angle,
    /// looking up or down
    pub vertical_angle: Angle,
    pub radius: f32,
    pub height: f32,
    /// Sprites are moved up if they would be below it.
    pub floor: f32,
    /// Sprites are moved down if they would be above it.
    pub ceiling: f32,
    /// The sprite or model, and the brightness.
    pub state: Option<StateId>,
    /// The number of tics left in this state.
    pub tics: i32,
    pub flags: RenderFlags,
    /// From 0 (invisible) to 1.
    pub visibility: f32,
    pub player: Option<PlayerId>,
    /// sides in a fight, for the status bar
    pub side: ClassSet,
}

flag_set! {
    /// What the renderer, the automap and the status bar need to know of the three sets of flags
    /// and the health of a map object.
    RenderFlags {
        /// [`ThingFlags::FUZZY`](crate::domain::ThingFlags)
        FUZZY = 1 << 0;
        /// [`ThingFlags::MISSILE`](crate::domain::ThingFlags)
        MISSILE = 1 << 1;
        /// [`ThingFlags::SPECIAL`](crate::domain::ThingFlags): an item, for the
        /// automap.
        SPECIAL = 1 << 2;
        /// [`ExtendedFlags::MONSTER`](crate::domain::ExtendedFlags), for the
        /// automap.
        MONSTER = 1 << 3;
        /// The health is 0 or less, for the automap.
        DEAD = 1 << 4;
        /// [`HyperFlags::HOVER`](crate::domain::HyperFlags)
        HOVER = 1 << 5;
        /// [`HyperFlags::TILT`](crate::domain::HyperFlags)
        TILT = 1 << 6;
        /// [`HyperFlags::NO_Z_BUFFER`](crate::domain::HyperFlags)
        NO_Z_BUFFER = 1 << 7;
        /// [`ExtendedFlags::CROUCHING`](crate::domain::ExtendedFlags), for the status bar.
        CROUCHING = 1 << 8;
    }
}
