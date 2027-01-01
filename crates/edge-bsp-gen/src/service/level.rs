use log::debug;

use crate::domain::NodeBuildError;
use crate::service::build_report::BuildReport;
use crate::service::polyobj::detect_polyobj_sectors;
use crate::service::seg::{ANG_EPSILON, compute_angle};
use crate::service::wad_levels::LevelLumps;

const LINEFLAG_TWO_SIDED: u16 = 4;

/// The data of a level.  References to other parts are indexes.
pub(super) struct Level {
    pub(super) name: String,
    /// The vertices of the WAD, and after them those of split segs.
    pub(super) vertices: Vec<Vertex>,
    /// How many of them are in the WAD.
    pub(super) num_normal_vert: usize,
    pub(super) sectors: Vec<Sector>,
    pub(super) sidedefs: Vec<Sidedef>,
    pub(super) linedefs: Vec<Linedef>,
}

pub(super) struct Vertex {
    // coordinates
    pub(super) x: f64,
    pub(super) y: f64,
    /// set of wall_tips.  List is kept in ANTI-clockwise order.
    tip_set: Vec<WallTip>,
}

/// a wall_tip is where a wall meets a vertex
struct WallTip {
    /// angle that line makes at vertex (degrees).
    angle: f64,

    // sectors on each side of wall.  Left is the side of increasing
    // angles, right is the side of decreasing angles.  Either can be
    // None for one sided walls.
    left: Option<usize>,
    right: Option<usize>,
}

pub(super) struct Sector {
    /// allow segs from other sectors to coexist in a subsector.
    pub(super) coalesce: bool,

    // suppress superfluous mini warnings
    pub(super) warned_facing: Option<usize>,
    pub(super) warned_unclosed: bool,
}

pub(super) struct Sidedef {
    /// adjacent sector.  Can be `None` (invalid sidedef)
    pub(super) sector: Option<usize>,
}

pub(super) struct Linedef {
    /// from this vertex...
    pub(super) start: usize,
    /// ... to this vertex
    pub(super) end: usize,

    /// right sidedef
    pub(super) right: Option<usize>,
    /// left sidede, or `None` if none
    pub(super) left: Option<usize>,

    /// line is marked two-sided
    pub(super) two_sided: bool,

    /// prefer not to split
    pub(super) is_precious: bool,

    /// zero length (line should be totally ignored)
    pub(super) zero_len: bool,

    /// sector is the same on both sides
    pub(super) self_ref: bool,

    pub(super) kind: u16,

    /// normally false, except when this linedef directly overlaps an earlier
    /// one (a rarely-used trick to create higher mid-masked textures).
    /// No segs should be created for these overlapping linedefs.
    pub(super) overlap: bool,
}

/// other info (angle, and hexen stuff) omitted.  We don't need to
/// write the THING lump, only read it.
pub(super) struct Thing {
    pub(super) x: i16,
    pub(super) y: i16,
    pub(super) kind: u16,
}

impl Level {
    /// Loads a level and analyses it (`LoadLevel`).
    pub(super) fn load(
        lumps: &LevelLumps,
        doing_hexen: bool,
        report: &BuildReport,
    ) -> Result<Level, NodeBuildError> {
        let name = lumps.name();
        let mut level = Level::read(name.clone(), lumps, doing_hexen)
            .map_err(|reason| NodeBuildError::BadLevel { level: name, reason })?;
        let things = read_things(lumps, doing_hexen);
        if things.is_empty() {
            // Note: no error if no things exist, even though technically a map
            // will be unplayable without the player starts.
            report.warn("Couldn't find any Things!");
        }
        debug!(
            "GLBSP: Loaded {} vertices, {} sectors, {} sides, {} lines, {} things",
            level.vertices.len(),
            level.sectors.len(),
            level.sidedefs.len(),
            level.linedefs.len(),
            things.len()
        );

        level.calculate_wall_tips();

        if doing_hexen {
            // -JL- Find sectors containing polyobjs
            detect_polyobj_sectors(&mut level, &things, report);
        }

        level.detect_overlapping_lines();
        Ok(level)
    }

    fn read(name: String, lumps: &LevelLumps, doing_hexen: bool) -> Result<Level, String> {
        let vertices: Vec<Vertex> = records(lumps, "VERTEXES", 4)
            .map(|raw| Vertex {
                x: f64::from(i16_at(raw, 0)),
                y: f64::from(i16_at(raw, 2)),
                tip_set: Vec::new(),
            })
            .collect();
        if vertices.is_empty() {
            return Err("Couldn't find any Vertices".to_owned());
        }

        let sectors: Vec<Sector> = records(lumps, "SECTORS", 26)
            .map(|raw| Sector {
                coalesce: is_special_tag(i16_at(raw, 24)),
                warned_facing: None,
                warned_unclosed: false,
            })
            .collect();
        if sectors.is_empty() {
            return Err("Couldn't find any Sectors".to_owned());
        }

        let sidedefs = records(lumps, "SIDEDEFS", 30)
            .map(|raw| {
                let sector = match u16_at(raw, 28) {
                    0xFFFF => None,
                    number => Some(look_up(number, sectors.len(), "sector")?),
                };
                Ok(Sidedef { sector })
            })
            .collect::<Result<Vec<Sidedef>, String>>()?;
        if sidedefs.is_empty() {
            return Err("Couldn't find any Sidedefs".to_owned());
        }

        let linedefs = records(lumps, "LINEDEFS", if doing_hexen { 16 } else { 14 })
            .map(|raw| Linedef::read(raw, doing_hexen, &vertices, &sidedefs))
            .collect::<Result<Vec<Linedef>, String>>()?;
        if linedefs.is_empty() {
            return Err("Couldn't find any Linedefs".to_owned());
        }

        Ok(Level {
            name,
            num_normal_vert: vertices.len(),
            vertices,
            sectors,
            sidedefs,
            linedefs,
        })
    }

    pub(super) fn num_gl_vert(&self) -> usize {
        self.vertices.len() - self.num_normal_vert
    }

    /// The coordinates of a vertex.
    pub(super) fn position(&self, vertex: usize) -> (f64, f64) {
        (self.vertices[vertex].x, self.vertices[vertex].y)
    }

    /// The sector of a side.  `None` if there is no side, or if it is invalid.
    pub(super) fn sector_of(&self, sidedef: Option<usize>) -> Option<usize> {
        sidedef.and_then(|side| self.sidedefs[side].sector)
    }

    /// computes the wall tips for all of the vertices
    fn calculate_wall_tips(&mut self) {
        for i in 0..self.linedefs.len() {
            let line = &self.linedefs[i];
            let (start, end) = (line.start, line.end);
            let (x1, y1) = self.position(start);
            let (x2, y2) = self.position(end);

            let left = self.sector_of(line.left);
            let right = self.sector_of(line.right);

            self.vertices[start].add_wall_tip(x2 - x1, y2 - y1, left, right);
            self.vertices[end].add_wall_tip(x1 - x2, y1 - y2, right, left);
        }
    }

    /// Marks lines which are at the same place as another one.
    fn detect_overlapping_lines(&mut self) {
        // Algorithm:
        //   Sort all lines by left-most vertex.
        //   Overlapping lines will then be near each other in this set.
        //   Note: does not detect partially overlapping lines.

        // both ends, the left-most first
        let ends: Vec<[(i32, i32); 2]> = self
            .linedefs
            .iter()
            .map(|line| {
                // the "lowest" vertex is normally the left-most, but if the
                // line is vertical, then the bottom-most (`LineVertexLowest`)
                let mut ends = [line.start, line.end].map(|vertex| {
                    let (x, y) = self.position(vertex);
                    (x as i32, y as i32)
                });
                ends.sort();
                ends
            })
            .collect();

        // sort array of indices.  Which line of a group remains depends on the order of
        // equal lines: `qsort` of the GNU library keeps it too.
        let mut array: Vec<usize> = (0..self.linedefs.len()).collect();
        array.sort_by_key(|&line| ends[line][0]);

        let mut count = 0;
        for (i, &a) in array.iter().enumerate() {
            for &b in &array[i + 1..] {
                if ends[a][0] != ends[b][0] {
                    break;
                }
                if ends[a][1] == ends[b][1] {
                    // found an overlap !
                    self.linedefs[b].overlap = true;
                    count += 1;
                }
            }
        }

        if count > 0 {
            debug!("GLBSP: Detected {count} overlapped linedefs");
        }
    }

    /// return a new vertex (with correct wall_tip info) for the split that
    /// happens along the given seg at the given location.
    ///
    /// The seg is between the sectors `sector` and `other_sector`, and goes in the
    /// direction (`pdx`, `pdy`).
    pub(super) fn new_vertex_from_split_seg(
        &mut self,
        (x, y): (f64, f64),
        (pdx, pdy): (f64, f64),
        sector: Option<usize>,
        other_sector: Option<usize>,
    ) -> usize {
        let mut vert = Vertex { x, y, tip_set: Vec::new() };

        // compute wall_tip info

        vert.add_wall_tip(-pdx, -pdy, sector, other_sector);
        vert.add_wall_tip(pdx, pdy, other_sector, sector);

        self.vertices.push(vert);
        self.vertices.len() - 1
    }

    /// check whether a line with the given delta coordinates and beginning
    /// at this vertex is open.  Returns a sector reference if it's open,
    /// or `None` if closed (void space or directly along a linedef).
    pub(super) fn vertex_check_open(
        &self,
        vertex: usize,
        dx: f64,
        dy: f64,
    ) -> Result<Option<usize>, String> {
        let tip_set = &self.vertices[vertex].tip_set;
        let angle = compute_angle(dx, dy);

        // first check whether there's a wall_tip that lies in the exact
        // direction of the given direction (which is relative to the
        // vertex).

        let in_this_direction = |tip: &WallTip| {
            let difference = (tip.angle - angle).abs();
            difference < ANG_EPSILON || difference > 360.0 - ANG_EPSILON
        };
        if tip_set.iter().any(in_this_direction) {
            // yes, found one
            return Ok(None);
        }

        // OK, now just find the first wall_tip whose angle is greater than
        // the angle we're interested in.  Therefore we'll be on the RIGHT
        // side of that wall_tip.

        if let Some(tip) = tip_set.iter().find(|tip| angle + ANG_EPSILON < tip.angle) {
            // found it
            return Ok(tip.right);
        }

        // no more tips, thus we must be on the LEFT side of the tip
        // with the largest angle.

        match tip_set.last() {
            Some(tip) => Ok(tip.left),
            None => Err(format!("Vertex {vertex} has no tips !")),
        }
    }
}

impl Vertex {
    /// `VertexAddWallTip`
    fn add_wall_tip(&mut self, dx: f64, dy: f64, left: Option<usize>, right: Option<usize>) {
        let tip = WallTip { angle: compute_angle(dx, dy), left, right };

        // find the correct place (order is increasing angle)
        let mut place = self.tip_set.len();
        while place > 0 && tip.angle + ANG_EPSILON < self.tip_set[place - 1].angle {
            place -= 1;
        }
        self.tip_set.insert(place, tip);
    }
}

impl Linedef {
    /// `GetLinedefs` and `GetLinedefsHexen`
    fn read(
        raw: &[u8],
        doing_hexen: bool,
        vertices: &[Vertex],
        sidedefs: &[Sidedef],
    ) -> Result<Linedef, String> {
        let start = look_up(u16_at(raw, 0), vertices.len(), "vertex")?;
        let end = look_up(u16_at(raw, 2), vertices.len(), "vertex")?;
        let flags = u16_at(raw, 4);
        // the specials of Hexen are not needed, and its lines have no tag
        let (kind, is_precious, sides) = if doing_hexen {
            (u16::from(raw[6]), false, 12)
        } else {
            (u16_at(raw, 6), is_special_tag(i16_at(raw, 8)), 10)
        };
        // -JL- Added missing sidedef handling that caused all sidedefs to be pruned
        // (nothing is pruned any more)
        let right = safe_look_up_sidedef(u16_at(raw, sides), sidedefs.len())?;
        let left = safe_look_up_sidedef(u16_at(raw, sides + 2), sidedefs.len())?;

        Ok(Linedef {
            start,
            end,
            right,
            left,
            // -JL- Added missing twosided flag handling that caused a broken reject
            two_sided: flags & LINEFLAG_TWO_SIDED != 0,
            is_precious,
            // check for zero-length line
            zero_len: vertices[start].x == vertices[end].x && vertices[start].y == vertices[end].y,
            self_ref: match (left, right) {
                (Some(left), Some(right)) => sidedefs[left].sector == sidedefs[right].sector,
                _ => false,
            },
            kind,
            overlap: false,
        })
    }
}

/// `GetThings` and `GetThingsHexen`
fn read_things(lumps: &LevelLumps, doing_hexen: bool) -> Vec<Thing> {
    if doing_hexen {
        // -JL- Hexen thing definition
        let thing = |raw| Thing { x: i16_at(raw, 2), y: i16_at(raw, 4), kind: u16_at(raw, 10) };
        records(lumps, "THINGS", 20).map(thing).collect()
    } else {
        let thing = |raw| Thing { x: i16_at(raw, 0), y: i16_at(raw, 2), kind: u16_at(raw, 6) };
        records(lumps, "THINGS", 10).map(thing).collect()
    }
}

/// The complete records of a lump.  None if the lump does not exist.
fn records<'a>(
    lumps: &'a LevelLumps,
    name: &str,
    size: usize,
) -> impl Iterator<Item = &'a [u8]> + use<'a> {
    lumps.find(name).unwrap_or_default().chunks_exact(size)
}

/// Lines and sectors with these tags are treated specially, see `coalesce` and
/// `is_precious`.
fn is_special_tag(tag: i16) -> bool {
    (900..1000).contains(&tag)
}

fn look_up(number: u16, count: usize, what: &str) -> Result<usize, String> {
    let index = usize::from(number);
    if index < count { Ok(index) } else { Err(format!("No such {what} number #{index}")) }
}

/// `SafeLookupSidedef`
fn safe_look_up_sidedef(number: u16, count: usize) -> Result<Option<usize>, String> {
    // also other negative numbers, if there is no such side
    if number == 0xFFFF || (usize::from(number) >= count && number >= 0x8000) {
        return Ok(None);
    }
    look_up(number, count, "sidedef").map(Some)
}

fn u16_at(raw: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([raw[at], raw[at + 1]])
}

fn i16_at(raw: &[u8], at: usize) -> i16 {
    u16_at(raw, at) as i16
}
