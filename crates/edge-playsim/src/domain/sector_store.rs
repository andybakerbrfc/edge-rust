use std::fmt;
use std::ops::{Index, IndexMut};

use edge_core::domain::{
    ExtraFloorAppearance, ExtraFloorKind, ExtraFloorStore, GameEvent, LineId, Plane, SectorId,
};

use crate::domain::{ControlledFloor, Sector};

/// All sectors of the level (`sectors` and `numsectors`), and what connects them:
/// extrafloors.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectorStore {
    sectors: Vec<Sector>,
}

/// An extrafloor cannot be created.  In C++, this ends the program.
#[derive(Clone, Debug, PartialEq)]
pub struct ExtraFloorError {
    pub sector: SectorId,
    pub bottom: f32,
    pub top: f32,
    pub reason: ExtraFloorFit,
}

/// Why an extrafloor does not fit (`exfloor_fit_e`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExtraFloorFit {
    /// The top is below the bottom.
    UpsideDown,
    StuckInCeiling,
    StuckInFloor,
    StuckInExtraFloor,
}

impl fmt::Display for ExtraFloorError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let ExtraFloorError { sector: SectorId(sector), bottom, top, reason } = self;
        let place = match reason {
            ExtraFloorFit::UpsideDown => {
                return write!(
                    f,
                    "Bad Extrafloor in sector #{sector}: z range is {bottom:.0} / {top:.0}"
                );
            }
            ExtraFloorFit::StuckInCeiling => format!("sector #{sector}'s ceiling"),
            ExtraFloorFit::StuckInFloor => format!("sector #{sector}'s floor"),
            ExtraFloorFit::StuckInExtraFloor => format!("sector #{sector} in another extrafloor"),
        };
        write!(f, "Extrafloor with z range of {bottom:.0} / {top:.0} is stuck in {place}.")
    }
}

impl std::error::Error for ExtraFloorError {}

impl SectorStore {
    /// The position of each sector must be its id.
    pub fn new(sectors: Vec<Sector>) -> SectorStore {
        debug_assert!(sectors.iter().enumerate().all(|(i, sector)| sector.id() == SectorId(i)));
        SectorStore { sectors }
    }

    pub fn iter(&self) -> impl Iterator<Item = &Sector> {
        self.sectors.iter()
    }

    /// The sectors with this tag, in the order of their numbers
    /// (`P_FindSectorFromTag` and `tag_next`).
    ///
    /// -AJA- 1999/07/29: Keep sectors with same tag in a list.
    ///
    /// Rust searches them each time.
    pub fn with_tag(&self, tag: i32) -> impl Iterator<Item = SectorId> {
        let same = move |sector: &&Sector| sector.appearance().tag == tag;
        self.sectors.iter().filter(same).map(|sector| sector.id())
    }

    /// Moves the floor or ceiling by `distance`, but not the extrafloors which it
    /// controls (the first part of `P_SolidSectorMove`).
    ///
    /// The caller then calculates the gaps, and moves or crushes the things.
    pub fn move_plane(
        &mut self,
        id: SectorId,
        plane: Plane,
        distance: f32,
        events: &mut Vec<GameEvent>,
    ) {
        let height = self[id].appearance().height(plane) + distance;
        self[id].set_height(plane, height, events);
        self.flood_extra_floors(id, events);
    }

    /// Gives the extrafloors which this sector controls its own heights (the second
    /// part of `P_SolidSectorMove`).  The result is the sectors which contain them,
    /// for which the caller does the same as after
    /// [`move_plane`](SectorStore::move_plane).
    pub fn move_controlled_floors(
        &mut self,
        id: SectorId,
        events: &mut Vec<GameEvent>,
    ) -> Vec<SectorId> {
        let floor = self[id].appearance().floor_height;
        let ceiling = self[id].appearance().ceiling_height;
        let controlled = self[id].control_floors.clone();
        for &ControlledFloor { sector, line } in &controlled {
            let mut all = self[sector].appearance().extra_floors.clone();
            for extra_floor in all.solid.iter_mut().chain(&mut all.liquid) {
                if extra_floor.line == line {
                    let thick = extra_floor.kind.contains(ExtraFloorKind::THICK);
                    extra_floor.top = if thick { ceiling } else { floor };
                    extra_floor.bottom = floor;
                }
            }
            self.flood(sector, all, events);
        }
        controlled.into_iter().map(|floor| floor.sector).collect()
    }

    /// Creates an extrafloor in the sector `id` (`P_AddExtraFloor`).  `control` is the
    /// sector in front of the line, and `kind` that of the type of the line.
    ///
    /// The caller then calls [`flood_extra_floors`](SectorStore::flood_extra_floors) and
    /// calculates the gaps.
    pub fn add_extra_floor(
        &mut self,
        id: SectorId,
        line: LineId,
        control: SectorId,
        kind: ExtraFloorKind,
        events: &mut Vec<GameEvent>,
    ) -> Result<(), ExtraFloorError> {
        let bottom = self[control].appearance().floor_height;
        let top = if kind.contains(ExtraFloorKind::THICK) {
            self[control].appearance().ceiling_height
        } else {
            bottom
        };
        let error = |reason| ExtraFloorError { sector: id, bottom, top, reason };
        if top < bottom {
            return Err(error(ExtraFloorFit::UpsideDown));
        }

        let mut all = self[id].appearance().extra_floors.clone();
        let list = if kind.contains(ExtraFloorKind::LIQUID) {
            &mut all.liquid
        } else {
            // check if fits
            self.extra_floor_fits(id, bottom, top).map_err(error)?;
            &mut all.solid
        };
        // find place to link into.  The next one will be the next higher extrafloor,
        // or the end if this is the highest.
        let place = list.iter().position(|other| other.bottom > bottom).unwrap_or(list.len());
        list.insert(
            place,
            ExtraFloorAppearance { line, control, kind, top, bottom, properties: control },
        );

        // Insert into the dummy's linked list
        self[control].control_floors.insert(0, ControlledFloor { sector: id, line });
        self[id].set_extra_floors(all, events);
        Ok(())
    }

    /// Check if a solid extrafloor fits. (`P_ExtraFloorFits`)
    ///
    /// The highest extrafloor is not checked, see number 24 in
    /// `docs/observed-bugs.md`.
    pub fn extra_floor_fits(
        &self,
        id: SectorId,
        bottom: f32,
        top: f32,
    ) -> Result<(), ExtraFloorFit> {
        let sector = self[id].appearance();
        if top > sector.ceiling_height {
            return Err(ExtraFloorFit::StuckInCeiling);
        }
        if bottom < sector.floor_height {
            return Err(ExtraFloorFit::StuckInFloor);
        }
        if let [others @ .., _highest] = &sector.extra_floors.solid[..] {
            // here is another solid extrafloor, check for overlap
            if others.iter().any(|other| top > other.bottom && bottom < other.top) {
                return Err(ExtraFloorFit::StuckInExtraFloor);
            }
        }
        Ok(())
    }

    /// Finds the sectors whose properties count below each extrafloor
    /// (`P_FloodExtraFloors`).
    pub fn flood_extra_floors(&mut self, id: SectorId, events: &mut Vec<GameEvent>) {
        let all = self[id].appearance().extra_floors.clone();
        self.flood(id, all, events);
    }

    fn flood(
        &mut self,
        id: SectorId,
        mut all: ExtraFloorStore,
        events: &mut Vec<GameEvent>,
    ) {
        let sector_ceiling = self[id].appearance().ceiling_height;
        let mut flood = None;
        let mut last = None;
        all.properties = id;

        // traverse downwards, stagger both lists
        let mut solid = all.solid.iter_mut().rev().peekable();
        let mut liquid = all.liquid.iter_mut().rev().peekable();
        loop {
            let next = match (solid.peek(), liquid.peek()) {
                (Some(s), Some(l)) if s.bottom > l.bottom => solid.next(),
                (_, Some(_)) => liquid.next(),
                (_, None) => solid.next(),
            };
            let Some(current) = next else { break };
            let properties = current.control;

            if current.kind.contains(ExtraFloorKind::FLOODER) {
                current.properties = properties;
                last = Some(properties);
                flood = Some(properties);
                if current.kind.contains(ExtraFloorKind::LIQUID) && current.bottom >= sector_ceiling
                {
                    all.properties = properties;
                }
            } else if current.kind.contains(ExtraFloorKind::NO_SHADE) {
                current.properties = *last.get_or_insert(properties);
            } else {
                current.properties = flood.unwrap_or(properties);
                last = Some(current.properties);
            }
        }
        self[id].set_extra_floors(all, events);
    }
}

impl Index<SectorId> for SectorStore {
    type Output = Sector;

    fn index(&self, id: SectorId) -> &Sector {
        &self.sectors[id.0]
    }
}

impl IndexMut<SectorId> for SectorStore {
    fn index_mut(&mut self, id: SectorId) -> &mut Sector {
        &mut self.sectors[id.0]
    }
}
