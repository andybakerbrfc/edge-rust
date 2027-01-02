use crate::service::level::Level;
use crate::service::seg::Seg;

/// A rectangle of the map, with the segs in it (`superblock_t`).
#[derive(Clone, Default)]
pub(super) struct Superblock {
    /// parent of this block, or `None` for a top-level block
    parent: Option<usize>,

    // coordinates on map for this block, from lower-left corner to
    // upper-right corner.  Pseudo-inclusive, i.e (x,y) is inside block
    // if and only if x1 <= x < x2 and y1 <= y < y2.
    pub(super) x1: i32,
    pub(super) y1: i32,
    pub(super) x2: i32,
    pub(super) y2: i32,

    /// sub-blocks.  `None` when empty.  [0] has the lower coordinates, and
    /// [1] has the higher coordinates.  Division of a square always
    /// occurs horizontally (e.g. 512x512 -> 256x512 -> 256x256).
    pub(super) subs: [Option<usize>; 2],

    // number of real segs and minisegs contained by this block
    // (including all sub-blocks below it).
    pub(super) real_num: i32,
    pub(super) mini_num: i32,

    /// list of segs completely contained by this block.
    pub(super) segs: Option<usize>,
}

impl Superblock {
    /// `SUPER_IS_LEAF`
    fn is_leaf(&self) -> bool {
        self.x2 - self.x1 <= 256 && self.y2 - self.y1 <= 256
    }

    pub(super) fn is_empty(&self) -> bool {
        self.real_num + self.mini_num == 0
    }

    fn count(&mut self, seg: &Seg) {
        if seg.linedef.is_some() {
            self.real_num += 1;
        } else {
            self.mini_num += 1;
        }
    }
}

/// All superblocks, and the segs in them.  Both refer to each other by their indexes.
///
/// The segs of a block are linked by `Seg::next`, as in C: the partner of a split seg
/// must be added after it in a list that only the partner knows.
#[derive(Default)]
pub(super) struct SuperblockStore {
    pub(super) segs: Vec<Seg>,
    pub(super) blocks: Vec<Superblock>,
    /// Blocks which can be used again.
    quick_alloc_supers: Vec<usize>,
}

impl SuperblockStore {
    /// An empty block with these coordinates: x1, y1, x2 and y2.
    pub(super) fn new_super_block(&mut self, [x1, y1, x2, y2]: [i32; 4]) -> usize {
        let block = Superblock { x1, y1, x2, y2, ..Superblock::default() };
        match self.quick_alloc_supers.pop() {
            Some(index) => {
                // clear out any old rubbish
                self.blocks[index] = block;
                index
            }
            None => {
                self.blocks.push(block);
                self.blocks.len() - 1
            }
        }
    }

    /// free a super block.
    pub(super) fn free_super(&mut self, block: usize) {
        // recursively handle sub-blocks
        for sub in self.blocks[block].subs.into_iter().flatten() {
            self.free_super(sub);
        }

        // add block to quick-alloc list.
        self.quick_alloc_supers.push(block);
    }

    /// Adds a seg which is not in any list yet.
    pub(super) fn new_seg(&mut self, mut seg: Seg, level: &Level) -> Result<usize, String> {
        seg.recompute(level.position(seg.start), level.position(seg.end))?;
        self.segs.push(seg);
        Ok(self.segs.len() - 1)
    }

    /// Makes two segs partners of each other.
    pub(super) fn link_partners(&mut self, a: usize, b: usize) {
        self.segs[a].partner = Some(b);
        self.segs[b].partner = Some(a);
    }

    /// The segs of a list.
    pub(super) fn list(&self, first: Option<usize>) -> impl Iterator<Item = (usize, &Seg)> {
        std::iter::successors(first.map(|i| (i, &self.segs[i])), |(_, seg)| {
            seg.next.map(|i| (i, &self.segs[i]))
        })
    }

    /// Removes the first seg of a block itself, not of its sub-blocks.  The counts do
    /// not change.
    pub(super) fn take_first_seg(&mut self, block: usize) -> Option<usize> {
        let first = self.blocks[block].segs?;
        self.blocks[block].segs = self.segs[first].next;
        self.segs[first].block = None;
        Some(first)
    }

    /// add the seg to the given list
    pub(super) fn add_seg_to_super(&mut self, mut index: usize, seg: usize, level: &Level) {
        let ends = [self.segs[seg].start, self.segs[seg].end].map(|vertex| level.position(vertex));
        loop {
            let block = &mut self.blocks[index];

            // update seg counts
            block.count(&self.segs[seg]);

            let x_mid = (block.x1 + block.x2) / 2;
            let y_mid = (block.y1 + block.y2) / 2;

            // block is wider than it is high, or square
            let is_wide = block.x2 - block.x1 >= block.y2 - block.y1;

            let [p1, p2] = ends.map(|(x, y)| {
                if is_wide { x >= f64::from(x_mid) } else { y >= f64::from(y_mid) }
            });

            // block is a leaf -- no subdivision possible
            // line crosses midpoint -- link it in and return
            if block.is_leaf() || p1 != p2 {
                self.segs[seg].next = block.segs;
                self.segs[seg].block = Some(index);

                block.segs = Some(seg);
                return;
            }

            // OK, the seg lies in one half of this block.  Create the block
            // if it doesn't already exist, and loop back to add the seg.

            let child = usize::from(p1);
            index = match block.subs[child] {
                Some(sub) => sub,
                None => {
                    let mut corners = [block.x1, block.y1, block.x2, block.y2];
                    // the lower half gets a new upper edge, and the other way round
                    match (is_wide, p1) {
                        (true, true) => corners[0] = x_mid,
                        (true, false) => corners[2] = x_mid,
                        (false, true) => corners[1] = y_mid,
                        (false, false) => corners[3] = y_mid,
                    }
                    let sub = self.new_super_block(corners);
                    self.blocks[sub].parent = Some(index);
                    self.blocks[index].subs[child] = Some(sub);
                    sub
                }
            };
        }
    }

    /// increase the counts within the superblock, to account for the given
    /// seg being split.
    fn split_seg_in_super(&mut self, seg: usize) {
        let mut next = self.segs[seg].block;
        while let Some(block) = next {
            // update seg counts
            self.blocks[block].count(&self.segs[seg]);
            next = self.blocks[block].parent;
        }
    }

    /// Splits a seg and its partner.  Returns the new seg.
    // -AJA- Splits the given seg at the point (x,y).  The new seg is
    //       returned.  The old seg is shortened (the original start
    //       vertex is unchanged), whereas the new seg becomes the cut-off
    //       tail (keeping the original end vertex).
    //
    //       If the seg has a partner, than that partner is also split.
    //       NOTE WELL: the new piece of the partner seg is inserted into
    //       the same list as the partner seg (and after it) -- thus ALL
    //       segs (except the one we are currently splitting) must exist
    //       on a singly-linked list somewhere.
    //
    // Note: we must update the count values of any superblock that
    //       contains the seg (and/or partner), so that future processing
    //       is not fucked up by incorrect counts.
    pub(super) fn split_seg(
        &mut self,
        old_seg: usize,
        point: (f64, f64),
        level: &mut Level,
    ) -> Result<usize, String> {
        // update superblock, if needed
        self.split_seg_in_super(old_seg);

        let old = self.segs[old_seg];
        let partner_sector = old.partner.and_then(|partner| self.segs[partner].sector);
        let direction = (old.pdx, old.pdy);
        let new_vert =
            level.new_vertex_from_split_seg(point, direction, old.sector, partner_sector);

        // copy seg info
        let mut copy = old;
        copy.next = None;
        copy.start = new_vert;
        let new_seg = self.new_seg(copy, level)?;
        self.move_ends(old_seg, old.start, new_vert, level)?;

        // handle partners

        if let Some(partner) = old.partner {
            // update superblock, if needed
            self.split_seg_in_super(partner);

            // copy seg info
            let mut copy = self.segs[partner];
            let partner_end = copy.end;
            copy.end = new_vert;
            let new_partner = self.new_seg(copy, level)?;

            // IMPORTANT: keep partner relationship valid.
            self.link_partners(new_seg, new_partner);

            self.move_ends(partner, new_vert, partner_end, level)?;

            // link it into list
            self.segs[partner].next = Some(new_partner);
        }

        Ok(new_seg)
    }

    fn move_ends(
        &mut self,
        seg: usize,
        start: usize,
        end: usize,
        level: &Level,
    ) -> Result<(), String> {
        let seg = &mut self.segs[seg];
        (seg.start, seg.end) = (start, end);
        seg.recompute(level.position(start), level.position(end))
    }
}
