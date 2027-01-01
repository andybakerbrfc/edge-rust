use edge_core::domain::{Angle, LineId, SectorId, SubsectorId};

use crate::domain::{
    Bounds, BspError, BspParts, LinePart, LineShape, Node, NodeChild, Point, SectorShape, Seg,
    SegId, SegPart, SegWall, Subsector, VertexReference,
};

/// The shape of a level.
///
/// Nothing can change it.  It contains no data which only one of its users needs for
/// its own work, such as the objects in each subsector or a mark for visited lines.
#[derive(Clone, Debug, PartialEq)]
pub struct Bsp {
    lines: Vec<LineShape>,
    sectors: Vec<SectorShape>,
    segs: Vec<Seg>,
    subsectors: Vec<Subsector>,
    nodes: Vec<Node>,
    root: NodeChild,
    bounds: Bounds,
}

impl Bsp {
    /// Checks the data and calculates what is not in the level file (`LoadGLSegs`,
    /// `LoadSubsectors`, `LoadNodes`, `GroupLines` and `DetectDeepWaterTrick`).
    pub fn new(parts: &BspParts) -> Result<Bsp, BspError> {
        if parts.segs.is_empty() {
            return Err(BspError::NoSegs);
        }
        if parts.subsectors.is_empty() {
            return Err(BspError::NoSubsectors);
        }
        let lines = parts.lines.iter().enumerate();
        let lines = lines.map(|(i, line)| new_line(parts, i, line)).collect::<Result<Vec<_>, _>>()?;
        let mut subsectors = new_subsectors(parts)?;
        let segs = new_segs(parts, &lines, &subsectors)?;
        find_deep_water(&lines, &segs, &mut subsectors);
        check_nodes(parts)?;
        let root = match parts.nodes.len() {
            0 => NodeChild::Subsector(SubsectorId(0)),
            count => NodeChild::Node(count - 1),
        };
        Ok(Bsp {
            sectors: new_sectors(parts.sector_count, &lines, &subsectors),
            lines,
            segs,
            subsectors,
            nodes: parts.nodes.clone(),
            root,
            bounds: Bounds::around(parts.vertices.iter().copied()),
        })
    }

    pub fn line(&self, id: LineId) -> &LineShape {
        &self.lines[id.0]
    }

    pub fn lines(&self) -> &[LineShape] {
        &self.lines
    }

    pub fn sector(&self, id: SectorId) -> &SectorShape {
        &self.sectors[id.0]
    }

    pub fn sectors(&self) -> &[SectorShape] {
        &self.sectors
    }

    pub fn seg(&self, id: SegId) -> &Seg {
        &self.segs[id.0]
    }

    pub fn segs(&self) -> &[Seg] {
        &self.segs
    }

    pub fn subsector(&self, id: SubsectorId) -> &Subsector {
        &self.subsectors[id.0]
    }

    pub fn subsectors(&self) -> &[Subsector] {
        &self.subsectors
    }

    pub fn segs_of(&self, id: SubsectorId) -> &[Seg] {
        &self.segs[self.subsector(id).segs.clone()]
    }

    pub fn node(&self, number: usize) -> &Node {
        &self.nodes[number]
    }

    /// Where a walk through the tree starts (`root_node`).  It is a subsector if the
    /// level has only one.
    pub fn root(&self) -> NodeChild {
        self.root
    }

    /// A box around the whole level.
    pub fn bounds(&self) -> &Bounds {
        &self.bounds
    }

    /// `R_PointInSubsector`
    pub fn subsector_at(&self, point: Point) -> SubsectorId {
        let mut child = self.root;
        loop {
            match child {
                NodeChild::Node(number) => {
                    let node = &self.nodes[number];
                    child = node.children[node.division.side(point)];
                }
                NodeChild::Subsector(id) => return id,
            }
        }
    }
}

fn new_line(parts: &BspParts, i: usize, line: &LinePart) -> Result<LineShape, BspError> {
    let sectors_exist = [Some(line.front), line.back]
        .into_iter()
        .flatten()
        .all(|sector| sector.0 < parts.sector_count);
    let [start, end] = line.ends.map(|end| parts.vertices.get(end));
    match (start, end) {
        (Some(&start), Some(&end)) if sectors_exist => {
            Ok(LineShape::new(start, end, line.front, line.back))
        }
        _ => Err(BspError::InvalidLine(i)),
    }
}

/// The sector on this side of a line.
fn sector_of_side(line: &LinePart, side: usize) -> Option<SectorId> {
    match side {
        0 => Some(line.front),
        1 => line.back,
        _ => None,
    }
}

/// Without the references to deep water.
fn new_subsectors(parts: &BspParts) -> Result<Vec<Subsector>, BspError> {
    let new = |(i, segs): (usize, &std::ops::Range<usize>)| {
        let own = parts.segs.get(segs.clone()).filter(|own| !own.is_empty());
        let own = own.ok_or(BspError::InvalidSubsector(i))?;
        let wall = own.iter().position(|seg| seg.wall.is_some()).ok_or(BspError::NoSector(i))?;
        let number = segs.start + wall;
        let sector = match own[wall].wall {
            Some((line, side)) => {
                let line = parts.lines.get(line.0).ok_or(BspError::InvalidSeg(number))?;
                sector_of_side(line, side).ok_or(BspError::MissingSide(number))?
            }
            None => return Err(BspError::NoSector(i)),
        };
        Ok(Subsector { sector, segs: segs.clone(), deep_water: None })
    };
    parts.subsectors.iter().enumerate().map(new).collect()
}

fn new_segs(
    parts: &BspParts,
    lines: &[LineShape],
    subsectors: &[Subsector],
) -> Result<Vec<Seg>, BspError> {
    let mut fronts = vec![None; parts.segs.len()];
    for (i, subsector) in subsectors.iter().enumerate() {
        fronts[subsector.segs.clone()].fill(Some(SubsectorId(i)));
    }
    let new = |(i, seg): (usize, &SegPart)| {
        let [start, end] = seg.ends.map(|end| match end {
            VertexReference::Map(number) => parts.vertices.get(number),
            VertexReference::Gl(number) => parts.gl_vertices.get(number),
        });
        let (Some(&start), Some(&end)) = (start, end) else { return Err(BspError::InvalidSeg(i)) };
        let front = fronts[i].ok_or(BspError::UnusedSeg(i))?;
        let back = match seg.partner {
            Some(partner) => {
                let back = fronts.get(partner).ok_or(BspError::InvalidSeg(i))?;
                Some(back.ok_or(BspError::UnusedSeg(partner))?)
            }
            None => None,
        };

        let mut front_sector = subsectors[front.0].sector;
        let mut back_sector = None;
        let mut wall = None;
        if let Some((line, side)) = seg.wall {
            let part = parts.lines.get(line.0).ok_or(BspError::InvalidSeg(i))?;
            front_sector = sector_of_side(part, side).ok_or(BspError::MissingSide(i))?;
            if part.two_sided {
                back_sector = sector_of_side(part, side ^ 1);
            }
            let shape = &lines[line.0];
            let origin = if side == 0 { shape.start } else { shape.end };
            wall = Some(SegWall { line, side, offset: origin.distance(start) });
        }
        Ok(Seg {
            start,
            end,
            angle: Angle::between(start.x, start.y, end.x, end.y),
            length: start.distance(end),
            partner: seg.partner.map(SegId),
            front,
            back,
            front_sector,
            back_sector: back_sector.or(back.map(|back| subsectors[back.0].sector)),
            wall,
        })
    };
    parts.segs.iter().enumerate().map(new).collect()
}

/// Builds sector line lists and subsector sector numbers.
/// Finds block bounding boxes for sectors. (`GroupLines`)
fn new_sectors(count: usize, lines: &[LineShape], subsectors: &[Subsector]) -> Vec<SectorShape> {
    let empty = (Vec::new(), Vec::new(), Bounds::EMPTY);
    let mut sectors = vec![empty; count];
    for (i, line) in lines.iter().enumerate() {
        let back = line.back.filter(|&back| back != line.front);
        for sector in [Some(line.front), back].into_iter().flatten() {
            let (own_lines, _, bounds) = &mut sectors[sector.0];
            own_lines.push(LineId(i));
            bounds.add(line.start);
            bounds.add(line.end);
        }
    }
    for (i, subsector) in subsectors.iter().enumerate().rev() {
        sectors[subsector.sector.0].1.push(SubsectorId(i));
    }
    let finish = |(lines, subsectors, bounds): (_, _, Bounds)| SectorShape {
        lines,
        subsectors,
        // set the degenmobj_t to the middle of the bounding box
        middle: bounds.middle(),
    };
    sectors.into_iter().map(finish).collect()
}

/// Some levels have sectors whose lines have the same sector on both sides, to show
/// water without a visible border.  This finds the sector around them
/// (`DetectDeepWaterTrick`).
fn find_deep_water(lines: &[LineShape], segs: &[Seg], subsectors: &mut [Subsector]) {
    // Which kinds of walls each subsector has.  After its sector was found, a
    // subsector counts as one with ordinary walls.
    let mut only_same = vec![false; subsectors.len()];
    let mut ordinary = vec![false; subsectors.len()];
    for seg in segs {
        if let Some(wall) = seg.wall {
            let line = &lines[wall.line.0];
            let kind = if line.back == Some(line.front) { &mut only_same } else { &mut ordinary };
            kind[seg.front.0] = true;
        }
    }
    for (same, &ordinary) in only_same.iter_mut().zip(&ordinary) {
        *same &= !ordinary;
    }

    let mut pass = 0;
    loop {
        pass += 1;
        let mut found = false;
        for i in 0..subsectors.len() {
            if !only_same[i] || ordinary[i] {
                continue;
            }
            // C++ ends the game if one of the segs has no partner.
            let mut neighbours = segs[subsectors[i].segs.clone()].iter().filter_map(|seg| seg.back);
            if let Some(neighbour) = neighbours.find(|neighbour| ordinary[neighbour.0]) {
                let neighbour = &subsectors[neighbour.0];
                subsectors[i].deep_water = Some(neighbour.deep_water.unwrap_or(neighbour.sector));
                ordinary[i] = true;
                found = true;
            }
        }
        if !found || pass >= 100 {
            return;
        }
    }
}

/// Every child must exist, and following them must come to an end.
fn check_nodes(parts: &BspParts) -> Result<(), BspError> {
    let nodes = &parts.nodes;
    for (i, node) in nodes.iter().enumerate() {
        let exists = |child: &NodeChild| match child {
            NodeChild::Node(number) => *number < nodes.len(),
            NodeChild::Subsector(id) => id.0 < parts.subsectors.len(),
        };
        if !node.children.iter().all(exists) {
            return Err(BspError::InvalidNode(i));
        }
    }

    #[derive(Clone, Copy, PartialEq)]
    enum Progress {
        New,
        Open,
        Done,
    }
    let mut progress = vec![Progress::New; nodes.len()];
    // the path to the current node, with the next child of each
    let mut path = Vec::new();
    if let Some(root) = nodes.len().checked_sub(1) {
        progress[root] = Progress::Open;
        path.push((root, 0));
    }
    while let Some((number, next)) = path.last_mut() {
        let Some(&child) = nodes[*number].children.get(*next) else {
            progress[*number] = Progress::Done;
            path.pop();
            continue;
        };
        *next += 1;
        if let NodeChild::Node(child) = child {
            match progress[child] {
                Progress::New => {
                    progress[child] = Progress::Open;
                    path.push((child, 0));
                }
                Progress::Open => return Err(BspError::EndlessNode(child)),
                Progress::Done => {}
            }
        }
    }
    Ok(())
}
