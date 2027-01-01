use edge_core::domain::{
    GameEvent, LineAppearance, LineEvent, LineId, LineTypeId, MapLineFlags, SurfaceEvent, WallPart,
};

use crate::domain::sector::scrolled;
use crate::domain::{SliderMove, VerticalGap};

/// A line of the level, with its sides (`line_t` and `side_t`).
///
/// Two kinds of fields, as in [`Mobj`](crate::domain::Mobj):
///
/// - **Public fields** are used only by the simulation.
/// - **What can be seen** is in [`Line::appearance`].  It can only be changed with
///   methods which add a [`GameEvent`].
///
/// The fields of `line_t` and `side_t` which are not here are listed in
/// `docs/data-structures.md`.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    id: LineId,
    appearance: LineAppearance,
    flags: MapLineFlags,
    /// slider thinker, normally `None`
    slider: Option<SliderMove>,

    // Animation related.
    pub tag: i32,
    /// How often the line can still be activated, or -1 for always.
    pub count: i32,
    /// current scrolling deltas of both sides (world coords)
    pub scroll: [SideScroll; 2],
    /// -AJA- 1999/07/19: Extra floor support.  We now keep track of the
    /// gaps between the front & back sectors here, instead of computing
    /// them each time in P_LineOpening() -- which got a lot more complex
    /// due to extra floors.  Now they only need to be recomputed when
    /// one of the sectors changes height.  The pointer here points into
    /// the single global array `vertgaps'.
    //
    // (In Rust, each line has its own list.)
    pub gaps: Vec<VerticalGap>,
}

/// The speed of each part of a side, in units per tic (`surface_t::scroll`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SideScroll {
    pub top: [f32; 2],
    pub middle: [f32; 2],
    pub bottom: [f32; 2],
}

impl Line {
    /// `appearance` needs only the visible flags.  `flags` has all of them.
    pub fn new(id: LineId, appearance: LineAppearance, flags: MapLineFlags) -> Line {
        Line {
            id,
            appearance: LineAppearance { flags: flags.visible(), ..appearance },
            flags,
            slider: None,
            tag: 0,
            count: 0,
            scroll: [SideScroll::default(); 2],
            gaps: Vec::new(),
        }
    }

    pub fn id(&self) -> LineId {
        self.id
    }

    /// Everything that the renderer knows too.
    pub fn appearance(&self) -> &LineAppearance {
        &self.appearance
    }

    pub fn flags(&self) -> MapLineFlags {
        self.flags
    }

    /// Creates an event only if the renderer or the automap uses one of the changed
    /// flags.
    pub fn set_flags(&mut self, flags: MapLineFlags, events: &mut Vec<GameEvent>) {
        self.flags = flags;
        self.change(LineEvent::FlagsChanged(flags.visible()), events);
    }

    /// `special`
    pub fn line_type(&self) -> Option<LineTypeId> {
        self.appearance.line_type
    }

    pub fn set_line_type(&mut self, line_type: Option<LineTypeId>, events: &mut Vec<GameEvent>) {
        self.change(LineEvent::TypeChanged(line_type), events);
    }

    /// `side` is 0 (right) or 1 (left).  Nothing happens if the line does not have it.
    pub fn change_surface(
        &mut self,
        side: usize,
        part: WallPart,
        change: SurfaceEvent,
        events: &mut Vec<GameEvent>,
    ) {
        self.change(LineEvent::SurfaceChanged { side, part, change }, events);
    }

    pub fn set_blocked(&mut self, blocked: bool, events: &mut Vec<GameEvent>) {
        self.change(LineEvent::BlockedChanged(blocked), events);
    }

    pub fn link_portal(&mut self, other: Option<LineId>, events: &mut Vec<GameEvent>) {
        self.change(LineEvent::PortalLinked(other), events);
    }

    /// Makes the line a sliding door, or an ordinary line (`slide_door`).
    pub fn set_sliding_door(&mut self, door: Option<LineTypeId>, events: &mut Vec<GameEvent>) {
        self.change(LineEvent::SlidingDoorChanged(door), events);
    }

    pub fn slider(&self) -> Option<&SliderMove> {
        self.slider.as_ref()
    }

    pub fn slider_mut(&mut self) -> Option<&mut SliderMove> {
        self.slider.as_mut()
    }

    /// The door starts to open (part of `EV_DoSlider`).
    pub fn start_slider(&mut self, slider: SliderMove, events: &mut Vec<GameEvent>) {
        self.set_sliding_door(Some(slider.line_type), events);
        self.slider = Some(slider);
        self.set_opening(0.0, events);
    }

    /// The door is closed again, or stays open for ever (part of
    /// `P_RunActiveSliders`).
    pub fn stop_slider(&mut self, events: &mut Vec<GameEvent>) {
        self.slider = None;
        self.set_opening(0.0, events);
    }

    /// current distance it has opened (`slider_move_t::opening`)
    pub fn opening(&self) -> f32 {
        self.appearance.opening
    }

    pub fn set_opening(&mut self, opening: f32, events: &mut Vec<GameEvent>) {
        self.change(LineEvent::Opened(opening), events);
    }

    /// Scrolls the textures of both sides by one step (part of `P_UpdateSpecials`).
    ///
    /// -KM- 1999/01/31 Use new method.
    /// -AJA- 1999/07/01: Handle both sidedefs.
    pub fn scroll_surfaces(&mut self, events: &mut Vec<GameEvent>) {
        for (side, scroll) in self.scroll.into_iter().enumerate() {
            let parts = [
                (WallPart::Top, scroll.top),
                (WallPart::Middle, scroll.middle),
                (WallPart::Bottom, scroll.bottom),
            ];
            for (part, delta) in parts {
                let Some(appearance) = &self.appearance.sides[side] else { continue };
                let offset = scrolled(appearance.surface(part).offset, delta);
                self.change_surface(side, part, SurfaceEvent::OffsetChanged(offset), events);
            }
        }
    }

    fn change(&mut self, event: LineEvent, events: &mut Vec<GameEvent>) {
        if self.appearance.apply(&event) {
            events.push(GameEvent::Line { id: self.id, event });
        }
    }
}
