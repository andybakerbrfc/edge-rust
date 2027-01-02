use crate::domain::surface::replace;
use crate::domain::{ExtraFloorStore, SectorId, SurfaceAppearance, SurfaceEvent};

/// The floor or the ceiling of a sector.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Plane {
    Floor,
    Ceiling,
}

/// `slope_plane_t`
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlopePlane {
    // Note: z coords are relative to the floor/ceiling height
    pub x1: f32,
    pub y1: f32,
    pub dz1: f32,
    pub x2: f32,
    pub y2: f32,
    pub dz2: f32,
}

/// Everything that both the simulation and the renderer know about a sector.
#[derive(Clone, Debug, PartialEq)]
pub struct SectorAppearance {
    /// The steps between sectors with the same tag look different on the automap.
    /// It never changes.
    pub tag: i32,
    // floor and ceiling heights
    pub floor_height: f32,
    pub ceiling_height: f32,
    pub floor: SurfaceAppearance,
    pub ceiling: SurfaceAppearance,
    // slope information, normally None
    pub floor_slope: Option<SlopePlane>,
    pub ceiling_slope: Option<SlopePlane>,
    /// The brightness, usually from 0 to 255.
    pub light: i32,
    /// The name of a colourmap.  Can be `None`.
    pub colourmap: Option<String>,
    pub extra_floors: ExtraFloorStore,
}

/// A change of a sector which can be seen.
///
/// The values are always the new ones, not differences.
#[derive(Clone, Debug, PartialEq)]
pub enum SectorEvent {
    HeightChanged { plane: Plane, height: f32 },
    SurfaceChanged { plane: Plane, change: SurfaceEvent },
    SlopeChanged { plane: Plane, slope: Option<SlopePlane> },
    LightChanged(i32),
    ColourmapChanged(Option<String>),
    /// An extrafloor was added or has moved, or its light comes from another sector.
    ExtraFloorsChanged(ExtraFloorStore),
}

impl SectorAppearance {
    /// A sector without slopes, colourmap and extrafloors.
    pub fn new(
        id: SectorId,
        tag: i32,
        heights: [f32; 2],
        surfaces: [SurfaceAppearance; 2],
        light: i32,
    ) -> SectorAppearance {
        let [floor_height, ceiling_height] = heights;
        let [floor, ceiling] = surfaces;
        SectorAppearance {
            tag,
            floor_height,
            ceiling_height,
            floor,
            ceiling,
            floor_slope: None,
            ceiling_slope: None,
            light,
            colourmap: None,
            extra_floors: ExtraFloorStore::none(id),
        }
    }

    pub fn height(&self, plane: Plane) -> f32 {
        match plane {
            Plane::Floor => self.floor_height,
            Plane::Ceiling => self.ceiling_height,
        }
    }

    pub fn surface(&self, plane: Plane) -> &SurfaceAppearance {
        match plane {
            Plane::Floor => &self.floor,
            Plane::Ceiling => &self.ceiling,
        }
    }

    /// Makes the change.  The result is false if this makes no difference, so that
    /// there is no need to tell others.
    pub fn apply(&mut self, event: &SectorEvent) -> bool {
        match event {
            SectorEvent::HeightChanged { plane: Plane::Floor, height } => {
                replace(&mut self.floor_height, *height)
            }
            SectorEvent::HeightChanged { plane: Plane::Ceiling, height } => {
                replace(&mut self.ceiling_height, *height)
            }
            SectorEvent::SurfaceChanged { plane: Plane::Floor, change } => self.floor.apply(change),
            SectorEvent::SurfaceChanged { plane: Plane::Ceiling, change } => {
                self.ceiling.apply(change)
            }
            SectorEvent::SlopeChanged { plane: Plane::Floor, slope } => {
                replace(&mut self.floor_slope, *slope)
            }
            SectorEvent::SlopeChanged { plane: Plane::Ceiling, slope } => {
                replace(&mut self.ceiling_slope, *slope)
            }
            SectorEvent::LightChanged(light) => replace(&mut self.light, *light),
            SectorEvent::ColourmapChanged(name) => replace(&mut self.colourmap, name.clone()),
            SectorEvent::ExtraFloorsChanged(all) => replace(&mut self.extra_floors, all.clone()),
        }
    }
}
