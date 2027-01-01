use crate::service::build_report::BuildReport;
use crate::service::level::Level;
use crate::service::seg::{DIST_EPSILON, Seg};

/// an "intersection" remembers the vertex that touches a BSP divider
/// line (especially a new vertex that is created at a seg split).
pub(super) struct Intersection {
    /// vertex in question
    pub(super) vertex: usize,

    /// how far along the partition line the vertex is.  Zero is at the
    /// partition seg's start point, positive values move in the same
    /// direction as the partition's direction, and negative values move
    /// in the opposite direction.
    along_dist: f64,

    /// TRUE if this intersection was on a self-referencing linedef
    pub(super) self_ref: bool,

    // sector on each side of the vertex (along the partition),
    // or None when that direction isn't OPEN.
    pub(super) before: Option<usize>,
    pub(super) after: Option<usize>,
}

/// The intersections with one partition line.
///
/// The intersection list is kept sorted by along_dist, in ascending order.
#[derive(Default)]
pub(super) struct CutList {
    pub(super) cuts: Vec<Intersection>,
}

impl CutList {
    /// `AddIntersection`
    pub(super) fn add(
        &mut self,
        vertex: usize,
        part: &Seg,
        self_ref: bool,
        level: &Level,
    ) -> Result<(), String> {
        // check if vertex already present
        if self.cuts.iter().any(|cut| cut.vertex == vertex) {
            return Ok(());
        }

        // create new intersection
        let (x, y) = level.position(vertex);
        let cut = Intersection {
            vertex,
            along_dist: part.parallel_dist(x, y),
            self_ref,
            before: level.vertex_check_open(vertex, -part.pdx, -part.pdy)?,
            after: level.vertex_check_open(vertex, part.pdx, part.pdy)?,
        };

        // enqueue the new intersection into the list
        let mut place = self.cuts.len();
        while place > 0 && cut.along_dist < self.cuts[place - 1].along_dist {
            place -= 1;
        }
        self.cuts.insert(place, cut);
        Ok(())
    }

    /// Merges intersections which are almost at the same place (step 1 of
    /// `AddMinisegs`).
    pub(super) fn merge_close_cuts(
        &mut self,
        level: &Level,
        report: &BuildReport,
    ) -> Result<(), String> {
        // the cuts which remain are moved to the front
        let mut merged: Vec<Intersection> = Vec::with_capacity(self.cuts.len());
        for next in self.cuts.drain(..) {
            let Some(cur) = merged.last_mut() else {
                merged.push(next);
                continue;
            };
            let len = next.along_dist - cur.along_dist;

            if len < -0.1 {
                return Err(format!(
                    "Bad order in intersect list: {:.3} > {:.3}",
                    cur.along_dist, next.along_dist
                ));
            }

            if len > 0.2 {
                merged.push(next);
                continue;
            }

            if len > DIST_EPSILON {
                let (x, y) = level.position(cur.vertex);
                report.mini_warn(&format!(
                    "Skipping very short seg (len={len:.3}) near ({x:.1},{y:.1})"
                ));
            }

            // merge the two intersections into one

            if cur.self_ref && !next.self_ref {
                if cur.before.is_some() && next.before.is_some() {
                    cur.before = next.before;
                }

                if cur.after.is_some() && next.after.is_some() {
                    cur.after = next.after;
                }

                cur.self_ref = false;
            }

            cur.before = cur.before.or(next.before);
            cur.after = cur.after.or(next.after);
        }
        self.cuts = merged;
        Ok(())
    }
}
