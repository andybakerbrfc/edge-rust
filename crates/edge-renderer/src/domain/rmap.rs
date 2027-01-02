use std::collections::{BTreeMap, BTreeSet};

use edge_core::domain::{
    GameEvent, ImageReference, LineId, MapLineFlags, SectorAppearance, SectorEvent, SectorId,
    SurfaceEvent,
};

use crate::domain::{Rline, Rsector};

/// The sectors and lines of the level, as the renderer sees them.
///
/// The shape of the level is in `Bsp` in `edge-bsp`.
#[derive(Clone, Debug, PartialEq)]
pub struct Rmap {
    /// The image which is replaced by the sky (`skyflatimage`).
    sky: ImageReference,
    sectors: Vec<Rsector>,
    lines: Vec<Rline>,
}

impl Rmap {
    /// An empty level.
    pub fn new(sky: ImageReference) -> Rmap {
        Rmap { sky, sectors: Vec::new(), lines: Vec::new() }
    }

    /// Follows a change in the simulation.  The events must arrive in their
    /// original order.
    pub fn apply(&mut self, event: &GameEvent) {
        match event {
            GameEvent::MapLoaded { sectors, lines } => {
                let sector = |appearance: &SectorAppearance| Rsector {
                    appearance: appearance.clone(),
                    sky_height: None,
                };
                self.sectors = sectors.iter().map(sector).collect();
                let lines = lines.iter().map(|appearance| Rline {
                    mapped: appearance.flags.contains(MapLineFlags::MAPPED),
                    appearance: appearance.clone(),
                });
                self.lines = lines.collect();
                self.compute_sky_heights();
            }
            GameEvent::Sector { id, event } => {
                self.sectors[id.0].appearance.apply(event);
                if let SectorEvent::SurfaceChanged {
                    change: SurfaceEvent::ImageChanged(Some(image)),
                    ..
                } = event
                    && *image == self.sky
                {
                    self.compute_sky_heights();
                }
            }
            GameEvent::Line { id, event } => {
                self.lines[id.0].appearance.apply(event);
            }
            GameEvent::Mobj { .. } | GameEvent::Player { .. } | GameEvent::Sound(_) => {}
        }
    }

    pub fn sector(&self, id: SectorId) -> &Rsector {
        &self.sectors[id.0]
    }

    pub fn sectors(&self) -> &[Rsector] {
        &self.sectors
    }

    pub fn line(&self, id: LineId) -> &Rline {
        &self.lines[id.0]
    }

    pub fn lines(&self) -> &[Rline] {
        &self.lines
    }

    /// The renderer draws this line, so the automap shows it from now on.
    ///
    /// The automap is told by whoever draws it, see `edge-automap`.
    pub fn mark_mapped(&mut self, id: LineId) {
        self.lines[id.0].mapped = true;
    }

    /// The lines which were drawn at least once.
    pub fn seen_lines(&self) -> BTreeSet<LineId> {
        let seen = self.lines.iter().enumerate().filter(|(_, line)| line.mapped);
        seen.map(|(i, _)| LineId(i)).collect()
    }

    /// See [`Rworld::restore`](crate::domain::Rworld::restore).
    pub(crate) fn restore_seen_lines(&mut self, seen: &BTreeSet<LineId>) {
        for (i, line) in self.lines.iter_mut().enumerate() {
            line.mapped = seen.contains(&LineId(i));
        }
    }

    /// The sector whose light and colourmap are visible at this height
    /// (`R_PointGetProps`).
    pub fn properties_at(&self, id: SectorId, z: f32) -> &SectorAppearance {
        let sector = &self.sector(id).appearance;
        let source =
            sector.extra_floors.properties_at(z, sector.floor_height, sector.ceiling_height);
        &self.sector(source).appearance
    }

    fn is_sky(&self, sector: SectorId) -> bool {
        self.sector(sector).appearance.ceiling.image.as_ref() == Some(&self.sky)
    }

    /// This routine computes the sky height field in sector_t, which is
    /// the maximal sky height over all sky sectors (ceiling only) which
    /// are joined by 2S linedefs. (`R_ComputeSkyHeights`)
    ///
    /// Algorithm: Initially all sky sectors are in individual groups.  Now
    /// we scan the linedef list.  For each 2-sectored line with sky on
    /// both sides, merge the two groups into one.  Simple :).  We can
    /// compute the maximal height of the group as we go.
    ///
    /// As in C++, this happens when a level starts and when a plane becomes a sky,
    /// but not when a ceiling with a sky moves.
    fn compute_sky_heights(&mut self) {
        // The group of each sector.  It is the number of another sector of the same
        // group, or its own number in one of them.
        let mut groups: Vec<usize> = (0..self.sectors.len()).collect();
        fn find(groups: &[usize], mut sector: usize) -> usize {
            while groups[sector] != sector {
                sector = groups[sector];
            }
            sector
        }

        // --- make the pass over linedefs ---
        for line in &self.lines {
            let [Some(front), Some(back)] = &line.appearance.sides else { continue };
            // we require sky on both sides
            if self.is_sky(front.sector) && self.is_sky(back.sector) {
                let front = find(&groups, front.sector.0);
                let back = find(&groups, back.sector.0);
                // merge 'em baby...
                groups[back] = front;
            }
        }

        let mut heights: BTreeMap<usize, f32> = BTreeMap::new();
        for (i, sector) in self.sectors.iter().enumerate() {
            if self.is_sky(SectorId(i)) {
                let own = own_sky_height(&sector.appearance);
                let highest = heights.entry(find(&groups, i)).or_insert(own);
                *highest = highest.max(own);
            }
        }

        // --- now store the results, and free up ---
        for (i, sector) in self.sectors.iter_mut().enumerate() {
            if let Some(&height) = heights.get(&find(&groups, i)) {
                sector.sky_height = Some(height);
            }
        }
    }
}

/// The height of the sky over a sector without neighbours.
fn own_sky_height(sector: &SectorAppearance) -> f32 {
    // leave some room for tall sprites
    const SPR_H_MAX: f32 = 256.0;

    let (floor, ceiling) = (sector.floor_height, sector.ceiling_height);
    if ceiling < 30000.0 && ceiling > floor && ceiling < floor + SPR_H_MAX {
        floor + SPR_H_MAX
    } else {
        ceiling
    }
}
