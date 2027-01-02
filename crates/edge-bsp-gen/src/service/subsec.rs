use crate::service::build_report::BuildReport;
use crate::service::level::Level;
use crate::service::seg::{ANG_EPSILON, compute_angle};
use crate::service::superblock_store::SuperblockStore;

/// A convex part of the map (`subsec_t`).
pub(super) struct Subsec {
    /// list of segs
    pub(super) seg_list: Option<usize>,

    /// count of segs
    pub(super) seg_count: u32,

    // approximate middle point
    mid_x: f64,
    mid_y: f64,
}

impl Subsec {
    /// A subsector of the segs in the list which starts with `seg_list`.
    pub(super) fn new(seg_list: Option<usize>, store: &SuperblockStore, level: &Level) -> Subsec {
        // compute middle coordinates (`DetermineMiddle`)
        let (mut mid_x, mut mid_y) = (0.0, 0.0);
        let mut total = 0;
        for (_, cur) in store.list(seg_list) {
            let (start_x, start_y) = level.position(cur.start);
            let (end_x, end_y) = level.position(cur.end);
            mid_x += start_x + end_x;
            mid_y += start_y + end_y;

            total += 2;
        }
        let total = f64::from(total);
        Subsec { seg_list, seg_count: 0, mid_x: mid_x / total, mid_y: mid_y / total }
    }

    /// -AJA- Put the list of segs into clockwise order.
    ///       Uses the now famous "double bubble" sorter :).
    pub(super) fn clockwise_order(&mut self, store: &mut SuperblockStore, level: &Level) {
        // sort segs by angle (from the middle point to the start vertex).
        // The desired order (clockwise) means descending angles.
        // (The angle does not change, so calculate it only once.)
        let mut array: Vec<(usize, f64)> = store
            .list(self.seg_list)
            .map(|(index, seg)| {
                let (x, y) = level.position(seg.start);
                (index, compute_angle(x - self.mid_x, y - self.mid_y))
            })
            .collect();

        let mut i = 0;
        while i + 1 < array.len() {
            if array[i].1 + ANG_EPSILON < array[i + 1].1 {
                // swap 'em
                array.swap(i, i + 1);

                // bubble down
                i = i.saturating_sub(1);
            } else {
                // bubble up
                i += 1;
            }
        }

        // choose the seg that will be first (the game engine will typically use
        // that to determine the sector).  In particular, we don't like self
        // referencing linedefs (they are often used for deep-water effects).
        let mut first = 0;
        let mut score = -1;
        for (i, &(seg, _)) in array.iter().enumerate() {
            let cur_score = match store.segs[seg].linedef {
                None => 0,
                Some(line) if level.linedefs[line].self_ref => 2,
                Some(_) => 3,
            };
            if cur_score > score {
                first = i;
                score = cur_score;
            }
        }

        // transfer sorted array back into sub
        array.rotate_left(first);
        self.seg_list = None;
        for &(seg, _) in array.iter().rev() {
            store.segs[seg].next = self.seg_list;
            self.seg_list = Some(seg);
        }
    }

    /// `RenumberSubsecSegs`
    pub(super) fn renumber_segs(&mut self, store: &mut SuperblockStore, next_index: &mut u32) {
        self.seg_count = 0;
        let mut next = self.seg_list;
        while let Some(cur) = next {
            store.segs[cur].index = Some(*next_index);
            *next_index += 1;

            self.seg_count += 1;
            next = store.segs[cur].next;
        }
    }

    /// Warns if the edges do not form a closed line (`SanityCheckClosed`).
    pub(super) fn check_closed(
        &self,
        number: usize,
        store: &SuperblockStore,
        level: &Level,
        report: &BuildReport,
    ) {
        let segs: Vec<(usize, usize)> =
            store.list(self.seg_list).map(|(_, seg)| (seg.start, seg.end)).collect();
        let starts = segs.iter().cycle().skip(1);
        let gaps = segs
            .iter()
            .zip(starts)
            .filter(|((_, end), (start, _))| level.position(*end) != level.position(*start))
            .count();

        if gaps > 0 {
            report.mini_warn(&format!(
                "Subsector #{number} near ({:.1},{:.1}) is not closed ({gaps} gaps, {} segs)",
                self.mid_x,
                self.mid_y,
                segs.len()
            ));
        }
    }

    /// Warns if segs of different sectors are in this subsector
    /// (`SanityCheckSameSector`).
    pub(super) fn check_same_sector(
        &self,
        store: &SuperblockStore,
        level: &mut Level,
        report: &BuildReport,
    ) {
        // All subsectors must come from same sector unless it's marked
        // "special" with sector tag >= 900. Original idea, Lee Killough
        let mut segs = store
            .list(self.seg_list)
            .filter_map(|(_, seg)| Some((seg.sector?, seg.linedef)))
            .filter(|&(sector, _)| !level.sectors[sector].coalesce);

        // find a suitable seg for comparison
        let Some((compare, _)) = segs.next() else {
            return;
        };

        let others: Vec<(usize, Option<usize>)> =
            segs.filter(|&(sector, _)| sector != compare).collect();
        for (sector, linedef) in others {
            // prevent excessive number of warnings
            if level.sectors[compare].warned_facing == Some(sector) {
                continue;
            }

            level.sectors[compare].warned_facing = Some(sector);

            let line = linedef.map(|line| format!(" (line #{line})")).unwrap_or_default();
            report.mini_warn(&format!(
                "Sector #{compare} has sidedef facing #{sector}{line} near ({:.0},{:.0}).",
                self.mid_x, self.mid_y
            ));
        }
    }

    /// `SanityCheckHasRealSeg`
    pub(super) fn check_has_real_seg(
        &self,
        number: usize,
        store: &SuperblockStore,
    ) -> Result<(), String> {
        if store.list(self.seg_list).any(|(_, seg)| seg.linedef.is_some()) {
            return Ok(());
        }
        Err(format!(
            "Subsector #{number} near ({:.1},{:.1}) has no real seg !",
            self.mid_x, self.mid_y
        ))
    }
}
