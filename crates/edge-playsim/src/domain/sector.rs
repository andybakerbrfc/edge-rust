use edge_core::domain::{
    ExtraFloorStore, GameEvent, LineId, MobjId, Plane, PlayerId, Position, SectorAppearance,
    SectorEvent, SectorId, SectorTypeId, SlopePlane, SoundEvent, SoundFlags, SoundId, SoundRole,
    SoundSource, SoundStart, SurfaceEvent,
};

use crate::domain::VerticalGap;

/// A sector: a part of the level with the same floor and ceiling (`sector_t`).
///
/// Two kinds of fields, as in [`Mobj`](crate::domain::Mobj):
///
/// - **Public fields** are used only by the simulation.
/// - **What can be seen** is in [`Sector::appearance`].  It can only be changed with
///   methods which add a [`GameEvent`].
///
/// The fields of `sector_t` which are not here are listed in
/// `docs/data-structures.md`.
#[derive(Clone, Debug, PartialEq)]
pub struct Sector {
    id: SectorId,
    appearance: SectorAppearance,

    /// The rest of `props`.
    pub properties: SectorProperties,
    // current scrolling deltas (world coords)
    pub floor_scroll: [f32; 2],
    pub ceiling_scroll: [f32; 2],

    /// list of extrafloors that this sector controls.  Empty means
    /// that this sector is not a controller.
    ///
    /// The newest one comes first.
    pub control_floors: Vec<ControlledFloor>,

    /// 0 = untraversed, 1,2 = sndlines-1
    pub sound_traversed: i32,
    /// player# that made a sound (starting at 0), or `None`
    pub sound_player: Option<PlayerId>,
    /// origin for any sounds played by the sector
    pub sound_origin: Position,

    /// touch list: objects in or touching this sector
    //
    // Touch Node
    //
    // -AJA- Used for remembering things that are inside or touching
    // sectors.  The idea is blatantly copied from BOOM: there are two
    // lists running through each node, (a) list for things, to remember
    // what sectors they are in/touch, (b) list for sectors, holding what
    // things are in or touch them.
    //
    // NOTE: we use the same optimisation: in P_UnsetThingPos we just
    // clear all the `mo' fields to NULL.  During P_SetThingPos we find
    // the first NULL `mo' field (i.e. as an allocation).  The interesting
    // part is that we only need to unlink the node from the sector list
    // (and relink) if the sector in that node is different.  Thus saving
    // work for the common case where the sector(s) don't change.
    //
    // CAVEAT: this means that very little should be done in between
    // P_UnsetThingPos and P_SetThingPos calls, ideally just load some new
    // x/y position.  Avoid especially anything that scans the sector
    // touch lists.
    //
    // (In Rust, list (a) is `Mobj::touched_sectors` and list (b) is this one.
    // There are no nodes.)
    pub touching: Vec<MobjId>,

    /// keep track of vertical sight gaps within the sector.  This is
    /// just a much more convenient form of the info in the extrafloor
    /// list.
    pub sight_gaps: Vec<VerticalGap>,
}

/// Stores the properties that affect each vertical region
/// (`region_properties_t`), without those which can be seen.
#[derive(Clone, Debug, PartialEq)]
pub struct SectorProperties {
    /// special type (e.g. damaging)
    ///
    /// The number from the level file, or 0.
    pub number: i32,
    pub special: Option<SectorTypeId>,
    // -KM- 1998/10/29 Added gravity + friction
    pub gravity: f32,
    pub friction: f32,
    pub viscosity: f32,
    pub drag: f32,
    /// pushing sector information (normally all zero)
    pub push: [f32; 3],
}

impl Default for SectorProperties {
    fn default() -> SectorProperties {
        SectorProperties {
            number: 0,
            special: None,
            gravity: 8.0,
            friction: 0.9063,
            viscosity: 0.0,
            drag: 0.99,
            push: [0.0; 3],
        }
    }
}

/// An extrafloor in another sector, which moves with this one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ControlledFloor {
    /// The sector which contains it.
    pub sector: SectorId,
    pub line: LineId,
}

impl Sector {
    pub fn new(id: SectorId, appearance: SectorAppearance, properties: SectorProperties) -> Sector {
        Sector {
            id,
            appearance,
            properties,
            floor_scroll: [0.0; 2],
            ceiling_scroll: [0.0; 2],
            control_floors: Vec::new(),
            sound_traversed: 0,
            sound_player: None,
            sound_origin: Position::default(),
            touching: Vec::new(),
            sight_gaps: Vec::new(),
        }
    }

    pub fn id(&self) -> SectorId {
        self.id
    }

    /// Everything that the renderer knows too.
    pub fn appearance(&self) -> &SectorAppearance {
        &self.appearance
    }

    /// Changes only this height.  Extrafloors which this sector controls follow with
    /// [`SectorStore::move_controlled_floors`](crate::domain::SectorStore).
    pub fn set_height(&mut self, plane: Plane, height: f32, events: &mut Vec<GameEvent>) {
        self.change(SectorEvent::HeightChanged { plane, height }, events);
    }

    pub fn change_surface(
        &mut self,
        plane: Plane,
        change: SurfaceEvent,
        events: &mut Vec<GameEvent>,
    ) {
        self.change(SectorEvent::SurfaceChanged { plane, change }, events);
    }

    pub fn set_slope(
        &mut self,
        plane: Plane,
        slope: Option<SlopePlane>,
        events: &mut Vec<GameEvent>,
    ) {
        self.change(SectorEvent::SlopeChanged { plane, slope }, events);
    }

    pub fn set_light(&mut self, light: i32, events: &mut Vec<GameEvent>) {
        self.change(SectorEvent::LightChanged(light), events);
    }

    pub fn set_colourmap(&mut self, colourmap: Option<&str>, events: &mut Vec<GameEvent>) {
        self.change(SectorEvent::ColourmapChanged(colourmap.map(str::to_owned)), events);
    }

    pub(crate) fn set_extra_floors(&mut self, all: ExtraFloorStore, events: &mut Vec<GameEvent>) {
        self.change(SectorEvent::ExtraFloorsChanged(all), events);
    }

    /// Scrolls the floor and the ceiling by one step (part of `P_UpdateSpecials`).
    pub fn scroll(&mut self, events: &mut Vec<GameEvent>) {
        for (plane, delta) in
            [(Plane::Floor, self.floor_scroll), (Plane::Ceiling, self.ceiling_scroll)]
        {
            let offset = scrolled(self.appearance.surface(plane).offset, delta);
            self.change_surface(plane, SurfaceEvent::OffsetChanged(offset), events);
        }
    }

    /// Starts a sound in the middle of the sector (`S_StartFX`).
    pub fn start_sound(&self, sound: SoundId, flags: SoundFlags, events: &mut Vec<GameEvent>) {
        events.push(GameEvent::Sound(SoundEvent::Started(SoundStart {
            sound,
            role: SoundRole::Level,
            source: SoundSource::Sector(self.id),
            position: Some(self.sound_origin),
            own_source: None,
            flags,
        })));
    }

    /// Stops all sounds of the sector (`S_StopFX`).
    pub fn stop_sounds(&self, events: &mut Vec<GameEvent>) {
        events.push(GameEvent::Sound(SoundEvent::Stopped(SoundSource::Sector(self.id))));
    }

    fn change(&mut self, event: SectorEvent, events: &mut Vec<GameEvent>) {
        if self.appearance.apply(&event) {
            events.push(GameEvent::Sector { id: self.id, event });
        }
    }
}

/// `ApplyScroll`
pub(crate) fn scrolled(offset: [f32; 2], delta: [f32; 2]) -> [f32; 2] {
    // prevent loss of precision (eventually stops the scrolling)
    [(offset[0] + delta[0]) % 4096.0, (offset[1] + delta[1]) % 4096.0]
}
