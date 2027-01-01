use crate::domain::{ExtraFloorKind, LineId, Plane, SectorId};

/// What the renderer and the automap need to know of a single extrafloor within a
/// sector (`extrafloor_t`).
///
/// -AJA- 2001/07/11: added this, replaces vert_region.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtraFloorAppearance {
    /// extrafloor linedef (frontsector == control sector).
    ///
    /// A line creates at most one extrafloor in each sector.
    pub line: LineId,
    /// The sector in front of this line.
    pub control: SectorId,
    /// type of extrafloor this is.
    ///
    /// It stays the same if the line gets another type, as in C++.
    pub kind: ExtraFloorKind,
    // top and bottom heights of the extrafloor.  For non-THICK
    // extrafloors, these are the same.  These are generally the same as
    // in the dummy sector, EXCEPT during the process of moving the
    // extrafloor.
    //
    pub top: f32,
    pub bottom: f32,
    /// properties used for stuff below us
    ///
    /// They are those of this sector.
    pub properties: SectorId,
}

impl ExtraFloorAppearance {
    /// Where the upper surface comes from.  `sector` is the one which contains the
    /// extrafloor.
    pub fn top_surface(&self, sector: SectorId) -> (SectorId, Plane) {
        // Handle the BOOMTEX flag (Boom compatibility)
        if self.kind.contains(ExtraFloorKind::BOOM_TEXTURE) {
            (sector, Plane::Floor)
        } else if self.kind.contains(ExtraFloorKind::THICK) {
            (self.control, Plane::Ceiling)
        } else {
            (self.control, Plane::Floor)
        }
    }

    /// Where the lower surface comes from.
    pub fn bottom_surface(&self) -> (SectorId, Plane) {
        // Handle the BOOMTEX flag (Boom compatibility)
        if self.kind.contains(ExtraFloorKind::BOOM_TEXTURE) {
            (self.control, Plane::Ceiling)
        } else {
            (self.control, Plane::Floor)
        }
    }
}

/// All extrafloors of a sector.
///
/// -AJA- 2001/07/11: New multiple extrafloor code.
///
/// Now the FLOORS ARE IMPLIED.  Unlike before, the floor below an
/// extrafloor is NOT stored in each extrafloor_t -- you must scan
/// down to find them, and use the sector's floor if you hit NULL.
///
/// (In Rust: the end of the list.)
//
// These are sorted by increasing heights, using
// bottom_h as the reference.  This is important, especially when a
// liquid extrafloor overlaps a solid one: using this rule, the
// liquid region will be higher than the solid one.
//
#[derive(Clone, Debug, PartialEq)]
pub struct ExtraFloorStore {
    /// The lowest one comes first (`bottom_ef` and `top_ef`).
    pub solid: Vec<ExtraFloorAppearance>,
    /// Liquid extrafloors are now kept in a separate list.  For many
    /// purposes (especially moving sectors) they otherwise just get in
    /// the way.
    ///
    /// This is the order in which they were added.  It does not change when they
    /// move, as in C++ (`bottom_liq` and `top_liq`).
    pub liquid: Vec<ExtraFloorAppearance>,
    /// properties that are active for this sector (top-most extrafloor).
    /// This may be different than the sector's actual properties (the
    /// "props" field) due to flooders.
    ///
    /// They are those of this sector.
    pub properties: SectorId,
}

impl ExtraFloorStore {
    /// `sector` is the one which contains them.
    pub fn none(sector: SectorId) -> ExtraFloorStore {
        ExtraFloorStore { solid: Vec::new(), liquid: Vec::new(), properties: sector }
    }

    /// Both lists together, from the lowest to the highest.
    pub fn upwards(&self) -> impl Iterator<Item = &ExtraFloorAppearance> {
        let mut solid = self.solid.iter().peekable();
        let mut liquid = self.liquid.iter().peekable();
        std::iter::from_fn(move || match (solid.peek(), liquid.peek()) {
            (Some(s), Some(l)) if s.bottom < l.bottom => solid.next(),
            (_, Some(_)) => liquid.next(),
            (_, None) => solid.next(),
        })
    }

    /// The sector whose light and colourmap are visible at this height
    /// (`R_PointGetProps`).  `floor` and `ceiling` are the heights of the sector
    /// itself.
    pub fn properties_at(&self, z: f32, floor: f32, ceiling: f32) -> SectorId {
        let mut floor = floor;
        // traverse extrafloors upwards
        for extra_floor in self.upwards() {
            // ignore liquids in the middle of THICK solids, or below real
            // floor or above real ceiling
            //
            if extra_floor.bottom < floor || extra_floor.bottom > ceiling {
                continue;
            }
            if z < extra_floor.top {
                return extra_floor.properties;
            }
            floor = extra_floor.top;
        }
        // extrafloors were exhausted, must be top area
        self.properties
    }
}
