/// smallest distance between two points before being considered equal
pub(super) const DIST_EPSILON: f64 = 1.0 / 128.0;

/// smallest degrees between two angles before being considered equal
pub(super) const ANG_EPSILON: f64 = 1.0 / 1024.0;

/// Part of a side of a linedef, or an invisible edge of a subsector (`seg_t`).
///
/// All references are indexes.
#[derive(Clone, Copy)]
pub(super) struct Seg {
    /// link for list
    pub(super) next: Option<usize>,

    /// from this vertex...
    pub(super) start: usize,
    /// ... to this vertex
    pub(super) end: usize,

    /// linedef that this seg goes along, or `None` if miniseg
    pub(super) linedef: Option<usize>,

    /// adjacent sector, or `None` if invalid sidedef or miniseg
    pub(super) sector: Option<usize>,

    /// 0 for right, 1 for left
    pub(super) side: u16,

    /// seg on other side, or `None` if one-sided.  This relationship is
    /// always one-to-one -- if one of the segs is split, the partner seg
    /// must also be split.
    pub(super) partner: Option<usize>,

    /// seg index.  Only valid once the seg has been added to a
    /// subsector.  `None` means it is invalid -- there
    /// shouldn't be any of these once the BSP tree has been built.
    pub(super) index: Option<u32>,

    /// the superblock that contains this seg, or `None` if the seg is no
    /// longer in any superblock (e.g. now in a subsector).
    pub(super) block: Option<usize>,

    // precomputed data for faster calculations
    pub(super) psx: f64,
    pub(super) psy: f64,
    pub(super) pex: f64,
    pub(super) pey: f64,
    pub(super) pdx: f64,
    pub(super) pdy: f64,

    pub(super) p_length: f64,
    p_para: f64,
    p_perp: f64,

    /// linedef that this seg initially comes from.  For "real" segs,
    /// this is just the same as the 'linedef' field above.  For
    /// "minisegs", this is the linedef of the partition line.
    pub(super) source_line: Option<usize>,
}

impl Seg {
    /// A seg of `linedef`, or a miniseg without it.  Its position is still missing, see
    /// [`Seg::recompute`].
    pub(super) fn new(
        start: usize,
        end: usize,
        linedef: Option<usize>,
        side: u16,
        sector: Option<usize>,
        source_line: Option<usize>,
    ) -> Seg {
        Seg {
            next: None,
            start,
            end,
            linedef,
            sector,
            side,
            partner: None,
            index: None,
            block: None,
            psx: 0.0,
            psy: 0.0,
            pex: 0.0,
            pey: 0.0,
            pdx: 0.0,
            pdy: 0.0,
            p_length: 0.0,
            p_para: 0.0,
            p_perp: 0.0,
            source_line,
        }
    }

    /// Fill in the fields 'len', 'pdx', 'pdy', etc... from the coordinates of both ends
    /// (`RecomputeSeg`).  Fails if they are the same.
    pub(super) fn recompute(&mut self, start: (f64, f64), end: (f64, f64)) -> Result<(), String> {
        (self.psx, self.psy) = start;
        (self.pex, self.pey) = end;
        self.pdx = self.pex - self.psx;
        self.pdy = self.pey - self.psy;

        self.p_length = compute_dist(self.pdx, self.pdy);

        if self.p_length <= 0.0 {
            let (x, y) = start;
            return Err(format!("Seg near ({x:.1},{y:.1}) has zero p_length."));
        }

        self.p_perp = self.psy * self.pdx - self.psx * self.pdy;
        self.p_para = -self.psx * self.pdx - self.psy * self.pdy;
        Ok(())
    }

    /// compute the parallel distance from a partition line to a point
    /// (`UtilParallelDist`).
    pub(super) fn parallel_dist(&self, x: f64, y: f64) -> f64 {
        (x * self.pdx + y * self.pdy + self.p_para) / self.p_length
    }

    /// compute the perpendicular distance from a partition line to a point
    /// (`UtilPerpDist`).
    pub(super) fn perp_dist(&self, x: f64, y: f64) -> f64 {
        (x * self.pdy - y * self.pdx + self.p_perp) / self.p_length
    }
}

/// compute distance from (0,0) to (dx,dy)
pub(super) fn compute_dist(dx: f64, dy: f64) -> f64 {
    (dx * dx + dy * dy).sqrt()
}

/// Translate (dx, dy) into an angle value (degrees)
pub(super) fn compute_angle(dx: f64, dy: f64) -> f64 {
    if dx == 0.0 {
        return if dy > 0.0 { 90.0 } else { 270.0 };
    }

    let angle = dy.atan2(dx) * 180.0 / std::f64::consts::PI;
    if angle < 0.0 { angle + 360.0 } else { angle }
}
