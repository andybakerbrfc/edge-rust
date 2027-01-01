use log::debug;

use crate::domain::NodeBuildError;
use crate::service::bbox::Bbox;
use crate::service::build_progress::BuildProgress;
use crate::service::build_report::BuildReport;
use crate::service::cut_list::CutList;
use crate::service::level::Level;
use crate::service::partition_picker::PartitionPicker;
use crate::service::seg::{DIST_EPSILON, Seg, compute_dist};
use crate::service::subsec::Subsec;
use crate::service::superblock_store::SuperblockStore;

/// A node or a subsector, by its index.
#[derive(Clone, Copy)]
pub(super) enum Child {
    Node(usize),
    Subsec(usize),
}

pub(super) struct Node {
    // starting point
    pub(super) x: i32,
    pub(super) y: i32,
    // offset to ending point
    pub(super) dx: i32,
    pub(super) dy: i32,

    // right & left children
    pub(super) right: (Child, Bbox),
    pub(super) left: (Child, Bbox),
}

/// The result: what is stored in the GL lumps.
pub(super) struct BspTree {
    /// In the order of `GL_NODES`.  The root is the last one.
    pub(super) nodes: Vec<Node>,
    pub(super) subsecs: Vec<Subsec>,
    /// In the order of `GL_SEGS`.
    pub(super) segs: Vec<Seg>,
}

/// Recursively create nodes.
///
/// Split a list of segs into two using the method described at bottom
/// of the file, this was taken from OBJECTS.C in the DEU5beta source.
///
/// This is done by scanning all of the segs and finding the one that
/// does the least splitting and has the least difference in numbers of
/// segs on either side.
///
/// If the ones on the left side make a SSector, then create another SSector
/// else put the segs into lefts list.
/// If the ones on the right side make a SSector, then create another SSector
/// else put the segs into rights list.
///
/// Rewritten by Andrew Apted (-AJA-), 1999-2000.
pub(super) struct BspBuilder<'a, 'p> {
    level: &'a mut Level,
    progress: &'a mut BuildProgress<'p>,
    report: &'a BuildReport,
    store: SuperblockStore,
    nodes: Vec<Node>,
    subsecs: Vec<Subsec>,
}

impl<'a, 'p> BspBuilder<'a, 'p> {
    /// Builds the tree of a level.  Split segs add vertices to the level.
    pub(super) fn build(
        level: &'a mut Level,
        progress: &'a mut BuildProgress<'p>,
        report: &'a BuildReport,
    ) -> Result<BspTree, NodeBuildError> {
        let name = level.name.clone();
        let builder = BspBuilder {
            level,
            progress,
            report,
            store: SuperblockStore::default(),
            nodes: Vec::new(),
            subsecs: Vec::new(),
        };
        builder.run().map_err(|reason| NodeBuildError::Internal { level: name, reason })
    }

    fn run(mut self) -> Result<BspTree, String> {
        // create initial segs
        let seg_list = self.create_segs()?;
        let seg_bbox = self.find_limits(seg_list);

        // recursively create nodes
        let root = self.build_nodes(seg_list, 0, &seg_bbox)?;
        let num_complete_seg = self.clockwise_bsp_tree()?;

        // sort segs into ascending index
        let mut segs = self.store.segs;
        if segs.iter().any(|seg| seg.index.is_none()) {
            return Err("Seg never reached a subsector !".to_owned());
        }
        // partners refer to the old order
        let indexes: Vec<Option<u32>> = segs.iter().map(|seg| seg.index).collect();
        for seg in &mut segs {
            seg.partner = seg.partner.and_then(|partner| indexes[partner]).map(|i| i as usize);
        }
        segs.sort_by_key(|seg| seg.index);
        if segs.len() != num_complete_seg as usize {
            return Err(format!("segs miscounted ({} != {num_complete_seg})", segs.len()));
        }

        debug!(
            "GLBSP: Built {} NODES, {} SSECTORS, {} SEGS, {} VERTEXES",
            self.nodes.len(),
            self.subsecs.len(),
            segs.len(),
            self.level.vertices.len()
        );
        let nodes = in_file_order(root, self.nodes);
        Ok(BspTree { nodes, subsecs: self.subsecs, segs })
    }

    /// The block for the whole level, with the coordinates x1, y1, x2 and y2
    /// (`InitBlockmap`).  Each side is 128 units times a power of two.
    fn level_bounds(&self) -> [i32; 4] {
        // find limits of linedefs, and store as map limits
        let mut map_bbox = Bbox::empty();
        for line in self.level.linedefs.iter().filter(|line| !line.zero_len) {
            map_bbox.add(self.level.position(line.start), self.level.position(line.end));
        }
        debug!(
            "GLBSP: Map goes from ({},{}) to ({},{})",
            map_bbox.minx, map_bbox.miny, map_bbox.maxx, map_bbox.maxy
        );

        let block_x = map_bbox.minx - (map_bbox.minx & 0x7);
        let block_y = map_bbox.miny - (map_bbox.miny & 0x7);

        let block_w = (map_bbox.maxx - block_x) / 128 + 1;
        let block_h = (map_bbox.maxy - block_y) / 128 + 1;

        [
            block_x,
            block_y,
            block_x + 128 * round_pow2(block_w),
            block_y + 128 * round_pow2(block_h),
        ]
    }

    /// scan all the linedef of the level and convert each sidedef into a
    /// seg (or seg pair).  Returns the list of segs.
    fn create_segs(&mut self) -> Result<usize, String> {
        let bounds = self.level_bounds();
        let block = self.store.new_super_block(bounds);

        // step through linedefs and get side numbers
        for i in 0..self.level.linedefs.len() {
            let line = &self.level.linedefs[i];

            // ignore zero-length lines
            // ignore overlapping lines
            if line.zero_len || line.overlap {
                continue;
            }

            // check for Humungously long lines
            let (start_x, start_y) = self.level.position(line.start);
            let (end_x, end_y) = self.level.position(line.end);
            let (dx, dy) = (start_x - end_x, start_y - end_y);
            if (dx.abs() >= 10000.0 || dy.abs() >= 10000.0) && compute_dist(dx, dy) >= 30000.0 {
                self.report
                    .warn(&format!("Linedef #{i} is VERY long, it may cause problems"));
            }

            let (start, end, two_sided) = (line.start, line.end, line.two_sided);
            let (right_side, left_side) = (line.right, line.left);
            let right = match right_side {
                Some(side) => Some(self.create_one_seg(block, i, start, end, side, 0)?),
                None => {
                    self.report.warn(&format!("Linedef #{i} has no right sidedef!"));
                    None
                }
            };

            if let Some(side) = left_side {
                let left = self.create_one_seg(block, i, end, start, side, 1)?;

                if let Some(right) = right {
                    // -AJA- Partner segs.  These always maintain a one-to-one
                    //       correspondence, so if one of the gets split, the
                    //       other one must be split too.

                    self.store.link_partners(left, right);
                }
            } else if two_sided {
                self.report.warn(&format!("Linedef #{i} is 2s but has no left sidedef"));
            }
        }

        Ok(block)
    }

    fn create_one_seg(
        &mut self,
        block: usize,
        line: usize,
        start: usize,
        end: usize,
        sidedef: usize,
        side: u16,
    ) -> Result<usize, String> {
        let sector = self.level.sidedefs[sidedef].sector;

        // check for bad sidedef
        if sector.is_none() {
            self.report.warn(&format!("Bad sidedef on linedef #{line} (Z_CheckHeap error)"));
            let problem = "One or more linedefs has a bad sidedef.";
            self.report.mark_soft_failure(&self.level.name, problem);
        }

        let seg = Seg::new(start, end, Some(line), side, sector, Some(line));
        let seg = self.store.new_seg(seg, self.level)?;
        self.store.add_seg_to_super(block, seg, self.level);
        Ok(seg)
    }

    /// takes the seg list and determines if it is convex.  When it is, the
    /// segs are converted to a subsector, which is returned.
    /// Otherwise the seg list is divided into
    /// two halves, a node is created by calling this routine recursively,
    /// and returned.
    ///
    /// The list is empty afterwards, and its block is freed.
    fn build_nodes(
        &mut self,
        seg_list: usize,
        depth: usize,
        bbox: &Bbox,
    ) -> Result<Child, String> {
        // pick best node to use.  None indicates convexicity
        let picker = PartitionPicker::new(&self.store, self.level);
        let Some(best) = picker.pick_node(seg_list, depth, bbox, self.progress) else {
            let subsec = self.create_subsec(seg_list)?;
            self.store.free_super(seg_list);
            return Ok(Child::Subsec(subsec));
        };

        // create left and right super blocks
        let list = &self.store.blocks[seg_list];
        let corners = [list.x1, list.y1, list.x2, list.y2];
        let lefts = self.store.new_super_block(corners);
        let rights = self.store.new_super_block(corners);

        // The partition itself is never split, so a copy stays correct.
        let part = self.store.segs[best];

        // divide the segs into two lists: left & right
        let mut cut_list = CutList::default();
        self.separate_segs(seg_list, &part, lefts, rights, &mut cut_list)?;
        self.store.free_super(seg_list);

        // sanity checks...
        if self.store.blocks[rights].is_empty() {
            return Err("Separated seg-list has no RIGHT side".to_owned());
        }
        if self.store.blocks[lefts].is_empty() {
            return Err("Separated seg-list has no LEFT side".to_owned());
        }

        self.add_minisegs(&part, lefts, rights, cut_list)?;

        let Some(linedef) = part.linedef else {
            return Err("a miniseg was used as partition".to_owned());
        };
        let line = &self.level.linedefs[linedef];
        let (from, to) =
            if part.side == 0 { (line.start, line.end) } else { (line.end, line.start) };
        let (from_x, from_y) = self.level.position(from);
        let (to_x, to_y) = self.level.position(to);
        let (x, y) = (from_x as i32, from_y as i32);
        let (mut dx, mut dy) = (to_x as i32 - x, to_y as i32 - y);

        // check for really long partition (overflows dx,dy in NODES)
        if part.p_length >= 30000.0 {
            if dx != 0 && dy != 0 && (dx & 1 != 0 || dy & 1 != 0) {
                self.report.mini_warn(&format!(
                    "Loss of accuracy on VERY long node: ({x},{y}) -> ({},{})",
                    x + dx,
                    y + dy
                ));
            }

            // the node is too long, and the (dx,dy) values should be halved
            // when writing into the NODES lump.
            dx /= 2;
            dy /= 2;
        }

        // find limits of vertices
        let left_bounds = self.find_limits(lefts);
        let right_bounds = self.find_limits(rights);

        let left = self.build_nodes(lefts, depth + 1, &left_bounds)?;
        let right = self.build_nodes(rights, depth + 1, &right_bounds)?;

        self.nodes.push(Node {
            x,
            y,
            dx,
            dy,
            right: (right, right_bounds),
            left: (left, left_bounds),
        });
        Ok(Child::Node(self.nodes.len() - 1))
    }

    /// take the given seg 'cur', compare it with the partition line, and
    /// determine it's fate: moving it into either the left or right lists
    /// (perhaps both, when splitting it in two).  Handles partners as
    /// well.  Updates the intersection list if the seg lies on or crosses
    /// the partition line.
    ///
    /// -AJA- I have rewritten this routine based on the EvalPartition
    ///       routine above (which I've also reworked, heavily).  I think
    ///       it is important that both these routines follow the exact
    ///       same logic when determining which segs should go left, right
    ///       or be split.
    ///
    /// (`EvalPartition` is in `partition_picker.rs` now.)
    fn divide_one_seg(
        &mut self,
        index: usize,
        part: &Seg,
        lefts: usize,
        rights: usize,
        cut_list: &mut CutList,
    ) -> Result<(), String> {
        let cur = self.store.segs[index];
        let self_ref = cur.linedef.is_some_and(|line| self.level.linedefs[line].self_ref);

        // get state of lines' relation to each other
        let (a, b) = if cur.source_line == part.source_line {
            (0.0, 0.0)
        } else {
            (part.perp_dist(cur.psx, cur.psy), part.perp_dist(cur.pex, cur.pey))
        };

        // check for being on the same line
        if a.abs() <= DIST_EPSILON && b.abs() <= DIST_EPSILON {
            cut_list.add(cur.start, part, self_ref, self.level)?;
            cut_list.add(cur.end, part, self_ref, self.level)?;

            // this seg runs along the same line as the partition.  check
            // whether it goes in the same direction or the opposite.

            let is_left = cur.pdx * part.pdx + cur.pdy * part.pdy < 0.0;
            let list = if is_left { lefts } else { rights };
            self.store.add_seg_to_super(list, index, self.level);
            return Ok(());
        }

        // check for right side
        if a > -DIST_EPSILON && b > -DIST_EPSILON {
            if a < DIST_EPSILON {
                cut_list.add(cur.start, part, self_ref, self.level)?;
            } else if b < DIST_EPSILON {
                cut_list.add(cur.end, part, self_ref, self.level)?;
            }

            self.store.add_seg_to_super(rights, index, self.level);
            return Ok(());
        }

        // check for left side
        if a < DIST_EPSILON && b < DIST_EPSILON {
            if a > -DIST_EPSILON {
                cut_list.add(cur.start, part, self_ref, self.level)?;
            } else if b > -DIST_EPSILON {
                cut_list.add(cur.end, part, self_ref, self.level)?;
            }

            self.store.add_seg_to_super(lefts, index, self.level);
            return Ok(());
        }

        // when we reach here, we have a and b non-zero and opposite sign,
        // hence this seg will be split by the partition line.

        let point = compute_intersection(&cur, part, a, b);
        let new_seg = self.store.split_seg(index, point, self.level)?;

        cut_list.add(self.store.segs[index].end, part, self_ref, self.level)?;

        let (cur_list, new_list) = if a < 0.0 { (lefts, rights) } else { (rights, lefts) };
        self.store.add_seg_to_super(cur_list, index, self.level);
        self.store.add_seg_to_super(new_list, new_seg, self.level);
        Ok(())
    }

    /// remove all the segs from the list, partitioning them into the left
    /// or right lists based on the given partition line.  Adds any
    /// intersections onto the intersection list as it goes.
    fn separate_segs(
        &mut self,
        seg_list: usize,
        part: &Seg,
        lefts: usize,
        rights: usize,
        cut_list: &mut CutList,
    ) -> Result<(), String> {
        while let Some(cur) = self.store.take_first_seg(seg_list) {
            self.divide_one_seg(cur, part, lefts, rights, cut_list)?;
        }

        // recursively handle sub-blocks
        for sub in self.store.blocks[seg_list].subs.into_iter().flatten() {
            self.separate_segs(sub, part, lefts, rights, cut_list)?;
        }
        Ok(())
    }

    /// Find the limits from a list of segs, by stepping through the segs
    /// and comparing the vertices at both ends.
    fn find_limits(&self, seg_list: usize) -> Bbox {
        let mut bbox = Bbox::empty();
        self.find_limit_worker(seg_list, &mut bbox);
        bbox
    }

    fn find_limit_worker(&self, block: usize, bbox: &mut Bbox) {
        let block = &self.store.blocks[block];
        for (_, cur) in self.store.list(block.segs) {
            bbox.add(self.level.position(cur.start), self.level.position(cur.end));
        }

        // recursive handle sub-blocks
        for sub in block.subs.into_iter().flatten() {
            self.find_limit_worker(sub, bbox);
        }
    }

    /// analyse the intersection list, and add any needed minisegs to the
    /// given seg lists (one miniseg on each side).
    fn add_minisegs(
        &mut self,
        part: &Seg,
        lefts: usize,
        rights: usize,
        mut cut_list: CutList,
    ) -> Result<(), String> {
        // STEP 1: fix problems the intersection list...

        cut_list.merge_close_cuts(self.level, self.report)?;

        // STEP 2: find connections in the intersection list...

        for pair in cut_list.cuts.windows(2) {
            let (cur, next) = (&pair[0], &pair[1]);
            let (cur_x, cur_y) = self.level.position(cur.vertex);
            let (next_x, next_y) = self.level.position(next.vertex);

            let (after, before) = match (cur.after, next.before) {
                (None, None) => continue,
                (Some(after), Some(before)) => (after, before),

                // check for some nasty OPEN/CLOSED or CLOSED/OPEN cases
                (Some(sector), None) | (None, Some(sector)) => {
                    let self_ref =
                        if cur.after.is_some() { cur.self_ref } else { next.self_ref };
                    if !self_ref && !self.level.sectors[sector].warned_unclosed {
                        self.report.mini_warn(&format!(
                            "Sector #{sector} is unclosed near ({:.1},{:.1})",
                            (cur_x + next_x) / 2.0,
                            (cur_y + next_y) / 2.0
                        ));
                        self.level.sectors[sector].warned_unclosed = true;
                    }
                    continue;
                }
            };

            // righteo, here we have definite open space.
            // do a sanity check on the sectors (just for good measure).

            let mut sector = after;
            if after != before {
                if !cur.self_ref && !next.self_ref {
                    self.report.mini_warn(&format!(
                        "Sector mismatch: #{after} ({cur_x:.1},{cur_y:.1}) != \
                         #{before} ({next_x:.1},{next_y:.1})"
                    ));
                }

                // choose the non-self-referencing sector when we can
                if cur.self_ref && !next.self_ref {
                    sector = before;
                }
            }

            // create the miniseg pair
            // leave 'linedef' field as None.
            // leave 'side' as zero too (not needed for minisegs).
            let miniseg = |start, end| Seg::new(start, end, None, 0, Some(sector), part.linedef);
            let seg = self.store.new_seg(miniseg(cur.vertex, next.vertex), self.level)?;
            let buddy = self.store.new_seg(miniseg(next.vertex, cur.vertex), self.level)?;
            self.store.link_partners(seg, buddy);

            // add the new segs to the appropriate lists
            self.store.add_seg_to_super(rights, seg, self.level);
            self.store.add_seg_to_super(lefts, buddy, self.level);
        }
        Ok(())
    }

    /// Create a subsector from a list of segs.  Returns its index.
    fn create_subsec(&mut self, seg_list: usize) -> Result<usize, String> {
        // copy segs into subsector
        let mut list = None;
        self.create_subsec_worker(seg_list, &mut list);

        self.subsecs.push(Subsec::new(list, &self.store, self.level));
        Ok(self.subsecs.len() - 1)
    }

    fn create_subsec_worker(&mut self, block: usize, list: &mut Option<usize>) {
        // unlink first seg from block
        while let Some(cur) = self.store.take_first_seg(block) {
            // link it into head of the subsector's list
            self.store.segs[cur].next = *list;
            *list = Some(cur);
        }

        // recursively handle sub-blocks
        for sub in self.store.blocks[block].subs.into_iter().flatten() {
            self.create_subsec_worker(sub, list);
        }
    }

    /// traverse the BSP tree and put all the segs in each subsector into
    /// clockwise order, and renumber the seg indices.  This cannot be done
    /// DURING BuildNodes() since splitting a seg with a partner may insert
    /// another seg into that partner's list -- usually in the wrong place
    /// order-wise.
    ///
    /// Returns the number of segs.
    fn clockwise_bsp_tree(&mut self) -> Result<u32, String> {
        let mut num_complete_seg = 0;
        for (number, sub) in self.subsecs.iter_mut().enumerate() {
            sub.clockwise_order(&mut self.store, self.level);
            sub.renumber_segs(&mut self.store, &mut num_complete_seg);

            // do some sanity checks
            sub.check_closed(number, &self.store, self.level, self.report);
            sub.check_same_sector(&self.store, self.level, self.report);
            sub.check_has_real_seg(number, &self.store)?;
        }
        Ok(num_complete_seg)
    }
}

/// The tree is built on the left first, but written on the right first, and a node comes
/// after its children.
fn in_file_order(root: Child, nodes: Vec<Node>) -> Vec<Node> {
    fn take(child: Child, nodes: &mut [Option<Node>], ordered: &mut Vec<Node>) -> Child {
        let Child::Node(index) = child else {
            return child;
        };
        let mut node = nodes[index].take().expect("each node has one parent");
        node.right.0 = take(node.right.0, nodes, ordered);
        node.left.0 = take(node.left.0, nodes, ordered);
        ordered.push(node);
        Child::Node(ordered.len() - 1)
    }

    let mut ordered = Vec::with_capacity(nodes.len());
    let mut nodes: Vec<Option<Node>> = nodes.into_iter().map(Some).collect();
    take(root, &mut nodes, &mut ordered);
    ordered
}

/// -AJA- In the quest for slime-trail annihilation :->, this routine
///       calculates the intersection location between the current seg
///       and the partitioning seg, and takes advantage of some common
///       situations like horizontal/vertical lines.
fn compute_intersection(cur: &Seg, part: &Seg, perp_c: f64, perp_d: f64) -> (f64, f64) {
    // horizontal partition against vertical seg
    if part.pdy == 0.0 && cur.pdx == 0.0 {
        return (cur.psx, part.psy);
    }

    // vertical partition against horizontal seg
    if part.pdx == 0.0 && cur.pdy == 0.0 {
        return (part.psx, cur.psy);
    }

    // 0 = start, 1 = end
    let ds = perp_c / (perp_c - perp_d);

    (
        if cur.pdx == 0.0 { cur.psx } else { cur.psx + cur.pdx * ds },
        if cur.pdy == 0.0 { cur.psy } else { cur.psy + cur.pdy * ds },
    )
}

/// Rounds the value _up_ to the nearest power of two.
fn round_pow2(x: i32) -> i32 {
    // also zero and negative values, if the level has no usable lines
    if x <= 2 { x } else { (x as u32).next_power_of_two() as i32 }
}

//---------------------------------------------------------------------------
//
//    This message has been taken, complete, from OBJECTS.C in DEU5beta
//    source.  It outlines the method used here to pick the nodelines.
//
// IF YOU ARE WRITING A DOOM EDITOR, PLEASE READ THIS:
//
// I spent a lot of time writing the Nodes builder.  There are some bugs in
// it, but most of the code is OK.  If you steal any ideas from this program,
// put a prominent message in your own editor to make it CLEAR that some
// original ideas were taken from DEU.  Thanks.
//
// While everyone was talking about LineDefs, I had the idea of taking only
// the Segs into account, and creating the Segs directly from the SideDefs.
// Also, dividing the list of Segs in two after each call to CreateNodes makes
// the algorithm faster.  I use several other tricks, such as looking at the
// two ends of a Seg to see on which side of the nodeline it lies or if it
// should be split in two.  I took me a lot of time and efforts to do this.
//
// I give this algorithm to whoever wants to use it, but with this condition:
// if your program uses some of the ideas from DEU or the whole algorithm, you
// MUST tell it to the user.  And if you post a message with all or parts of
// this algorithm in it, please post this notice also.  I don't want to speak
// legalese; I hope that you understand me...  I kindly give the sources of my
// program to you: please be kind with me...
//
// If you need more information about this, here is my E-mail address:
// Raphael.Quinet@eed.ericsson.se (Raphael Quinet).
//
// Short description of the algorithm:
//   1 - Create one Seg for each SideDef: pick each LineDef in turn.  If it
//       has a "first" SideDef, then create a normal Seg.  If it has a
//       "second" SideDef, then create a flipped Seg.
//   2 - Call CreateNodes with the current list of Segs.  The list of Segs is
//       the only argument to CreateNodes.
//   3 - Save the Nodes, Segs and SSectors to disk.  Start with the leaves of
//       the Nodes tree and continue up to the root (last Node).
//
// CreateNodes does the following:
//   1 - Pick a nodeline amongst the Segs (minimize the number of splits and
//       keep the tree as balanced as possible).
//   2 - Move all Segs on the right of the nodeline in a list (segs1) and do
//       the same for all Segs on the left of the nodeline (in segs2).
//   3 - If the first list (segs1) contains references to more than one
//       Sector or if the angle between two adjacent Segs is greater than
//       180 degrees, then call CreateNodes with this (smaller) list.
//       Else, create a SubSector with all these Segs.
//   4 - Do the same for the second list (segs2).
//   5 - Return the new node (its two children are already OK).
//
// Each time CreateSSector is called, the Segs are put in a global list.
// When there is no more Seg in CreateNodes' list, then they are all in the
// global list and ready to be saved to disk.
//
