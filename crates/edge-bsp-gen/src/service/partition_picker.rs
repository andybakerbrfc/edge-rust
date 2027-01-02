use crate::service::bbox::Bbox;
use crate::service::build_progress::BuildProgress;
use crate::service::level::Level;
use crate::service::seg::{DIST_EPSILON, Seg};
use crate::service::superblock_store::{Superblock, SuperblockStore};

/// The default of glBSP.  EDGE had no option to change it.
pub(super) const DEFAULT_FACTOR: i32 = 11;

const IFFY_LEN: f64 = 4.0;

const PRECIOUS_MULTIPLY: i32 = 100;

const SEG_FAST_THRESHHOLD: i32 = 200;

#[derive(Default)]
struct EvalInfo {
    cost: i32,

    real_left: i32,
    real_right: i32,
    mini_left: i32,
    mini_right: i32,
}

impl EvalInfo {
    /// `int` in C: with many near misses, the sum becomes negative.
    fn add_cost(&mut self, cost: i32) {
        self.cost = self.cost.wrapping_add(cost);
    }

    fn add_left(&mut self, check: &Seg) {
        if check.linedef.is_some() { self.real_left += 1 } else { self.mini_left += 1 }
    }

    fn add_right(&mut self, check: &Seg) {
        if check.linedef.is_some() { self.real_right += 1 } else { self.mini_right += 1 }
    }
}

/// To be able to divide the nodes down, this routine must decide which
/// is the best Seg to use as a nodeline. It does this by selecting the
/// line with least splits and has least difference of Segs on either
/// side of it.
///
/// Credit to Raphael Quinet and DEU, this routine is a copy of the
/// nodeline picker used in DEU5beta. I am using this method because
/// the method I originally used was not so good.
///
/// Rewritten by Lee Killough to significantly improve performance,
/// while not affecting results one bit in >99% of cases (some tiny
/// differences due to roundoff error may occur, but they are
/// insignificant).
///
/// Rewritten again by Andrew Apted (-AJA-), 1999-2000.
pub(super) struct PartitionPicker<'a> {
    store: &'a SuperblockStore,
    level: &'a Level,
}

impl<'a> PartitionPicker<'a> {
    pub(super) fn new(store: &'a SuperblockStore, level: &'a Level) -> PartitionPicker<'a> {
        PartitionPicker { store, level }
    }

    /// scan all the segs in the list, and choose the best seg to use as a
    /// partition line, returning it.  If no seg can be used, returns `None`.
    /// The 'depth' parameter is the current depth in the tree, used for
    /// computing  the current progress.
    pub(super) fn pick_node(
        &self,
        seg_list: usize,
        depth: usize,
        bbox: &Bbox,
        progress: &mut BuildProgress,
    ) -> Option<usize> {
        const DEPTH_COUNTS: [i32; 7] = [248, 100, 30, 10, 6, 4, 2];

        let list = &self.store.blocks[seg_list];
        let mut prog_step = 1 << 24;
        let mut build_step = 0;

        // compute info for showing progress
        if let Some(&count) = DEPTH_COUNTS.get(depth) {
            let total = list.real_num + list.mini_num;

            build_step = count;
            prog_step = 1 + (total - 1) / build_step;

            if total / prog_step < build_step {
                progress.build_pos += build_step - total / prog_step;
                build_step = total / prog_step;
                progress.update();
            }
        }

        // -AJA- another (optional) optimisation, when building just the GL
        //       nodes.  We assume that the original nodes are reasonably
        //       good choices, and re-use them as much as possible, saving
        //       *heaps* of time on really large levels.
        if list.real_num >= SEG_FAST_THRESHHOLD
            && let Some(best) = self.find_fast_seg(seg_list, bbox)
        {
            // update progress
            progress.build_pos += build_step;
            progress.update();
            return Some(best);
        }

        let mut search = Search { best: None, best_cost: i32::MAX, progress: 0, prog_step };
        self.pick_node_worker(seg_list, seg_list, &mut search, progress);

        // all finished, return best Seg
        search.best
    }

    fn pick_node_worker(
        &self,
        part_list: usize,
        seg_list: usize,
        search: &mut Search,
        progress: &mut BuildProgress,
    ) {
        let part_list = &self.store.blocks[part_list];

        // use each Seg as partition
        for (index, part) in self.store.list(part_list.segs) {
            // something for the user to look at
            search.progress += 1;

            if search.progress % search.prog_step == 0 {
                progress.build_pos += 1;
                progress.update();
            }

            // ignore minisegs as partition candidates
            if part.linedef.is_none() {
                continue;
            }

            // seg unsuitable or too costly ?
            match self.eval_partition(seg_list, part, search.best_cost) {
                Some(cost) if cost < search.best_cost => {
                    // we have a new better choice
                    search.best_cost = cost;

                    // remember which Seg
                    search.best = Some(index);
                }
                _ => {}
            }
        }

        // recursively handle sub-blocks
        for sub in part_list.subs.into_iter().flatten() {
            self.pick_node_worker(sub, seg_list, search, progress);
        }
    }

    fn find_fast_seg(&self, seg_list: usize, bbox: &Bbox) -> Option<usize> {
        let mid = ((bbox.minx + bbox.maxx) / 2, (bbox.miny + bbox.maxy) / 2);

        let mut best_h = None;
        let mut best_v = None;
        self.evaluate_fast_worker(seg_list, &mut best_h, &mut best_v, mid);

        let cost = |best: Option<usize>| {
            let part = &self.store.segs[best?];
            self.eval_partition(seg_list, part, 99999999)
        };

        match (cost(best_h), cost(best_v)) {
            (None, None) => None,
            (None, Some(_)) => best_v,
            (Some(_), None) => best_h,
            (Some(h_cost), Some(v_cost)) => {
                if v_cost < h_cost {
                    best_v
                } else {
                    best_h
                }
            }
        }
    }

    /// Finds the horizontal and the vertical seg closest to the middle.
    fn evaluate_fast_worker(
        &self,
        seg_list: usize,
        best_h: &mut Option<usize>,
        best_v: &mut Option<usize>,
        mid: (i32, i32),
    ) {
        let (mid_x, mid_y) = mid;
        let block = &self.store.blocks[seg_list];
        for (index, part) in self.store.list(block.segs) {
            // ignore minisegs as partition candidates
            if part.linedef.is_none() {
                continue;
            }

            if part.pdy == 0.0 {
                // horizontal seg
                let dist = |seg: usize| (self.store.segs[seg].psy as i32 - mid_y).abs();
                if best_h.is_none_or(|best| dist(index) < dist(best)) {
                    *best_h = Some(index);
                }
            } else if part.pdx == 0.0 {
                // vertical seg
                let dist = |seg: usize| (self.store.segs[seg].psx as i32 - mid_x).abs();
                if best_v.is_none_or(|best| dist(index) < dist(best)) {
                    *best_v = Some(index);
                }
            }
        }

        // handle sub-blocks recursively
        for sub in block.subs.into_iter().flatten() {
            self.evaluate_fast_worker(sub, best_h, best_v, mid);
        }
    }

    /// -AJA- Evaluate a partition seg & determine the cost, taking into
    ///       account the number of splits, difference between left &
    ///       right, and linedefs that are tagged 'precious'.
    ///
    /// Returns the computed cost, or `None` if the seg should be
    /// skipped altogether.
    fn eval_partition(&self, seg_list: usize, part: &Seg, best_cost: i32) -> Option<i32> {
        let mut info = EvalInfo::default();

        if self.eval_partition_worker(seg_list, part, best_cost, &mut info) {
            return None;
        }

        // make sure there is at least one real seg on each side
        if info.real_left == 0 || info.real_right == 0 {
            return None;
        }

        // increase cost by the difference between left & right
        info.add_cost(100 * (info.real_left - info.real_right).abs());

        // -AJA- allow miniseg counts to affect the outcome, but only to a
        //       lesser degree than real segs.

        info.add_cost(50 * (info.mini_left - info.mini_right).abs());

        // -AJA- Another little twist, here we show a slight preference for
        //       partition lines that lie either purely horizontally or
        //       purely vertically.

        if part.pdx != 0.0 && part.pdy != 0.0 {
            info.add_cost(25);
        }

        // a negative cost means "skip" too
        (info.cost >= 0).then_some(info.cost)
    }

    /// Returns true if a "bad seg" was found early.
    fn eval_partition_worker(
        &self,
        seg_list: usize,
        part: &Seg,
        best_cost: i32,
        info: &mut EvalInfo,
    ) -> bool {
        let factor = DEFAULT_FACTOR;
        let block = &self.store.blocks[seg_list];

        // -AJA- this is the heart of my superblock idea, it tests the
        //       _whole_ block against the partition line to quickly handle
        //       all the segs within it at once.  Only when the partition
        //       line intercepts the box do we need to go deeper into it.

        let num = box_on_line_side(block, part);

        if num < 0 {
            // LEFT

            info.real_left += block.real_num;
            info.mini_left += block.mini_num;
            return false;
        } else if num > 0 {
            // RIGHT

            info.real_right += block.real_num;
            info.mini_right += block.mini_num;
            return false;
        }

        // check partition against all Segs

        for (_, check) in self.store.list(block.segs) {
            // This is the heart of my pruning idea - it catches
            // bad segs early on. Killough

            if info.cost > best_cost {
                return true;
            }

            // get state of lines' relation to each other
            let (a, b) = if check.source_line == part.source_line {
                (0.0, 0.0)
            } else {
                (part.perp_dist(check.psx, check.psy), part.perp_dist(check.pex, check.pey))
            };
            let (fa, fb) = (a.abs(), b.abs());

            let is_precious =
                check.linedef.is_some_and(|line| self.level.linedefs[line].is_precious);

            // check for being on the same line
            if fa <= DIST_EPSILON && fb <= DIST_EPSILON {
                // this seg runs along the same line as the partition.  Check
                // whether it goes in the same direction or the opposite.

                if check.pdx * part.pdx + check.pdy * part.pdy < 0.0 {
                    info.add_left(check);
                } else {
                    info.add_right(check);
                }

                continue;
            }

            // -AJA- check for passing through a vertex.  Normally this is fine
            //       (even ideal), but the vertex could on a sector that we
            //       DONT want to split, and the normal linedef-based checks
            //       may fail to detect the sector being cut in half.  Thanks
            //       to Janis Legzdinsh for spotting this obscure bug.

            if (fa <= DIST_EPSILON || fb <= DIST_EPSILON) && is_precious {
                info.add_cost(40 * factor * PRECIOUS_MULTIPLY);
            }

            // check for right side
            if a > -DIST_EPSILON && b > -DIST_EPSILON {
                info.add_right(check);

                // check for a near miss
                if (a >= IFFY_LEN && b >= IFFY_LEN)
                    || (a <= DIST_EPSILON && b >= IFFY_LEN)
                    || (b <= DIST_EPSILON && a >= IFFY_LEN)
                {
                    continue;
                }

                // -AJA- near misses are bad, since they have the potential to
                //       cause really short minisegs to be created in future
                //       processing.  Thus the closer the near miss, the higher
                //       the cost.

                let qnty = if a <= DIST_EPSILON || b <= DIST_EPSILON {
                    IFFY_LEN / a.max(b)
                } else {
                    IFFY_LEN / a.min(b)
                };

                info.add_cost((f64::from(100 * factor) * (qnty * qnty - 1.0)) as i32);
                continue;
            }

            // check for left side
            if a < DIST_EPSILON && b < DIST_EPSILON {
                info.add_left(check);

                // check for a near miss
                if (a <= -IFFY_LEN && b <= -IFFY_LEN)
                    || (a >= -DIST_EPSILON && b <= -IFFY_LEN)
                    || (b >= -DIST_EPSILON && a <= -IFFY_LEN)
                {
                    continue;
                }

                // the closer the miss, the higher the cost (see note above)
                let qnty = if a >= -DIST_EPSILON || b >= -DIST_EPSILON {
                    IFFY_LEN / -a.min(b)
                } else {
                    IFFY_LEN / -a.max(b)
                };

                info.add_cost((f64::from(70 * factor) * (qnty * qnty - 1.0)) as i32);
                continue;
            }

            // When we reach here, we have a and b non-zero and opposite sign,
            // hence this seg will be split by the partition line.

            // If the linedef associated with this seg has a tag >= 900, treat
            // it as precious; i.e. don't split it unless all other options
            // are exhausted. This is used to protect deep water and invisible
            // lifts/stairs from being messed up accidentally by splits.

            if is_precious {
                info.add_cost(100 * factor * PRECIOUS_MULTIPLY);
            } else {
                info.add_cost(100 * factor);
            }

            // -AJA- check if the split point is very close to one end, which
            //       is quite an undesirable situation (producing really short
            //       segs).  This is perhaps _one_ source of those darn slime
            //       trails.  Hence the name "IFFY segs", and a rather hefty
            //       surcharge :->.

            if fa < IFFY_LEN || fb < IFFY_LEN {
                // the closer to the end, the higher the cost
                let qnty = IFFY_LEN / fa.min(fb);
                info.add_cost((f64::from(140 * factor) * (qnty * qnty - 1.0)) as i32);
            }
        }

        // handle sub-blocks recursively; stop if a "bad seg" was found
        block
            .subs
            .into_iter()
            .flatten()
            .any(|sub| self.eval_partition_worker(sub, part, best_cost, info))
    }
}

/// The best seg found so far.
struct Search {
    best: Option<usize>,
    best_cost: i32,
    progress: i32,
    prog_step: i32,
}

/// Returns -1 for left, +1 for right, or 0 for intersect.
fn point_on_line_side(part: &Seg, x: f64, y: f64) -> i32 {
    let perp = part.perp_dist(x, y);

    if perp.abs() <= DIST_EPSILON {
        return 0;
    }

    if perp < 0.0 { -1 } else { 1 }
}

/// check the relationship between the given box and the partition
/// line.  Returns -1 if box is on left side, +1 if box is on right
/// size, or 0 if the line intersects the box.
fn box_on_line_side(block: &Superblock, part: &Seg) -> i32 {
    let x1 = f64::from(block.x1) - IFFY_LEN * 1.5;
    let y1 = f64::from(block.y1) - IFFY_LEN * 1.5;
    let x2 = f64::from(block.x2) + IFFY_LEN * 1.5;
    let y2 = f64::from(block.y2) + IFFY_LEN * 1.5;

    let sign = |condition| if condition { 1 } else { -1 };

    // handle simple cases (vertical & horizontal lines)
    let (p1, p2) = if part.pdx == 0.0 {
        let down = sign(part.pdy >= 0.0);
        (down * sign(x1 > part.psx), down * sign(x2 > part.psx))
    } else if part.pdy == 0.0 {
        let right = sign(part.pdx >= 0.0);
        (right * sign(y1 < part.psy), right * sign(y2 < part.psy))
    }
    // now handle the cases of positive and negative slope
    else if part.pdx * part.pdy > 0.0 {
        (point_on_line_side(part, x1, y2), point_on_line_side(part, x2, y1))
    } else {
        // NEGATIVE
        (point_on_line_side(part, x1, y1), point_on_line_side(part, x2, y2))
    };

    if p1 == p2 { p1 } else { 0 }
}
