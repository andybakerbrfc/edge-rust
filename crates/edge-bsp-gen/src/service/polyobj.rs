use log::trace;

use crate::service::build_report::BuildReport;
use crate::service::level::{Level, Thing};
use crate::service::seg::DIST_EPSILON;

const HEXTYPE_POLY_START: u16 = 1;
const HEXTYPE_POLY_EXPLICIT: u16 = 5;

// -JL- Hexen polyobj thing types
const PO_SPAWN_TYPE: u16 = 3001;
const PO_SPAWNCRUSH_TYPE: u16 = 3002;

// -JL- ZDoom polyobj thing types
const ZDOOM_PO_SPAWN_TYPE: u16 = 9301;
const ZDOOM_PO_SPAWNCRUSH_TYPE: u16 = 9302;

const POLY_BOX_SZ: f64 = 10.0;

/// Protects sectors with a polyobj from being split.
///
/// Based on code courtesy of Janis Legzdinsh.
pub(super) fn detect_polyobj_sectors(level: &mut Level, things: &[Thing], report: &BuildReport) {
    // -JL- There's a conflict between Hexen polyobj thing types and Doom thing
    //      types. In Doom type 3001 is for Imp and 3002 for Demon. To solve
    //      this problem, first we are going through all lines to see if the
    //      level has any polyobjs. If found, we also must detect what polyobj
    //      thing types are used - Hexen ones or ZDoom ones. That's why we
    //      are going through all things searching for ZDoom polyobj thing
    //      types. If any found, we assume that ZDoom polyobj thing types are
    //      used, otherwise Hexen polyobj thing types are used.

    // -JL- First go through all lines to see if level contains any polyobjs
    let is_polyobj_line = |kind| kind == HEXTYPE_POLY_START || kind == HEXTYPE_POLY_EXPLICIT;
    if !level.linedefs.iter().any(|line| is_polyobj_line(line.kind)) {
        // -JL- No polyobjs in this level
        return;
    }

    // -JL- Detect what polyobj thing types are used - Hexen ones or ZDoom ones
    let is_zdoom_spawn =
        |kind| kind == ZDOOM_PO_SPAWN_TYPE || kind == ZDOOM_PO_SPAWNCRUSH_TYPE;
    // -JL- A ZDoom style polyobj thing found
    let hexen_style = !things.iter().any(|thing| is_zdoom_spawn(thing.kind));

    // -JL- non-zero if this sector contains a polyobj.
    let mut has_polyobj = vec![false; level.sectors.len()];
    for thing in things {
        // ignore everything except polyobj start spots
        let is_spawn = if hexen_style {
            // -JL- Hexen style polyobj things
            thing.kind == PO_SPAWN_TYPE || thing.kind == PO_SPAWNCRUSH_TYPE
        } else {
            // -JL- ZDoom style polyobj things
            is_zdoom_spawn(thing.kind)
        };
        if is_spawn {
            let (x, y) = (f64::from(thing.x), f64::from(thing.y));
            mark_polyobj_point(level, &mut has_polyobj, x, y, report);
        }
    }
}

fn mark_polyobj_sector(level: &mut Level, has_polyobj: &mut [bool], sector: Option<usize>) {
    let Some(number) = sector else {
        return;
    };

    // already marked ?
    if has_polyobj[number] {
        return;
    }
    trace!("GLBSP: Marking SECTOR {number}");

    // mark all lines of this sector as precious, to prevent the sector
    // from being split.
    has_polyobj[number] = true;

    for i in 0..level.linedefs.len() {
        let line = &level.linedefs[i];
        if level.sector_of(line.right) == sector || level.sector_of(line.left) == sector {
            level.linedefs[i].is_precious = true;
        }
    }
}

fn mark_polyobj_point(
    level: &mut Level,
    has_polyobj: &mut [bool],
    x: f64,
    y: f64,
    report: &BuildReport,
) {
    // -AJA- First we handle the "awkward" cases where the polyobj sits
    //       directly on a linedef or even a vertex.  We check all lines
    //       that intersect a small box around the spawn point.

    let min = ((x - POLY_BOX_SZ) as i32, (y - POLY_BOX_SZ) as i32);
    let max = ((x + POLY_BOX_SZ) as i32, (y + POLY_BOX_SZ) as i32);

    let mut inside_count = 0;
    for i in 0..level.linedefs.len() {
        let line = &level.linedefs[i];
        let [start, end] = [line.start, line.end].map(|vertex| {
            let (x, y) = level.position(vertex);
            (x as i32, y as i32)
        });
        if check_linedef_inside_box(min, max, start, end) {
            let (left, right) = (level.sector_of(line.left), level.sector_of(line.right));
            mark_polyobj_sector(level, has_polyobj, left);
            mark_polyobj_sector(level, has_polyobj, right);
            inside_count += 1;
        }
    }

    if inside_count > 0 {
        return;
    }

    // -AJA- Algorithm is just like in DEU: we cast a line horizontally
    //       from the given (x,y) position and find all linedefs that
    //       intersect it, choosing the one with the closest distance.
    //       If the point is sitting directly on a (two-sided) line,
    //       then we mark the sectors on both sides.

    let mut best_dist: f64 = 999999.0;
    let mut best_match = None;
    for line in &level.linedefs {
        let (x1, y1) = level.position(line.start);
        let (x2, y2) = level.position(line.end);

        // check vertical range
        if (y2 - y1).abs() < DIST_EPSILON {
            continue;
        }

        if (y > y1 + DIST_EPSILON && y > y2 + DIST_EPSILON)
            || (y < y1 - DIST_EPSILON && y < y2 - DIST_EPSILON)
        {
            continue;
        }

        let x_cut = x1 + (x2 - x1) * (y - y1) / (y2 - y1) - x;

        if x_cut.abs() < best_dist.abs() {
            // found a closer linedef

            best_match = Some(line);
            best_dist = x_cut;
        }
    }

    let Some(best_match) = best_match else {
        report.warn(&format!("Bad polyobj thing at ({x:.0},{y:.0})."));
        return;
    };

    let y1 = level.vertices[best_match.start].y;
    let y2 = level.vertices[best_match.end].y;

    // check orientation of line, to determine which side the polyobj is
    // actually on.
    let side = if (y1 > y2) == (best_dist > 0.0) { best_match.right } else { best_match.left };
    let sector = level.sector_of(side);
    if sector.is_none() {
        report.warn(&format!("Invalid Polyobj thing at ({x:.0},{y:.0})."));
        return;
    }

    mark_polyobj_sector(level, has_polyobj, sector);
}

/// Returns true if the line from `start` to `end` touches the box
/// (`CheckLinedefInsideBox`).
fn check_linedef_inside_box(
    (xmin, ymin): (i32, i32),
    (xmax, ymax): (i32, i32),
    start: (i32, i32),
    end: (i32, i32),
) -> bool {
    /// `from`, moved by the same part of `length` as `done` is of `whole`
    fn cut(from: i32, length: i32, done: i32, whole: i32) -> i32 {
        from + (f64::from(length) * f64::from(done) / f64::from(whole)) as i32
    }

    let ((mut x1, mut y1), (mut x2, mut y2)) = (start, end);
    let mut count = 2;
    loop {
        if y1 > ymax {
            if y2 > ymax {
                return false;
            }
            x1 = cut(x1, x2 - x1, ymax - y1, y2 - y1);
            y1 = ymax;
            count = 2;
            continue;
        }

        if y1 < ymin {
            if y2 < ymin {
                return false;
            }
            x1 = cut(x1, x2 - x1, ymin - y1, y2 - y1);
            y1 = ymin;
            count = 2;
            continue;
        }

        if x1 > xmax {
            if x2 > xmax {
                return false;
            }
            y1 = cut(y1, y2 - y1, xmax - x1, x2 - x1);
            x1 = xmax;
            count = 2;
            continue;
        }

        if x1 < xmin {
            if x2 < xmin {
                return false;
            }
            y1 = cut(y1, y2 - y1, xmin - x1, x2 - x1);
            x1 = xmin;
            count = 2;
            continue;
        }

        count -= 1;
        if count == 0 {
            // linedef touches block
            return true;
        }

        // swap end points
        std::mem::swap(&mut x1, &mut x2);
        std::mem::swap(&mut y1, &mut y2);
    }
}
