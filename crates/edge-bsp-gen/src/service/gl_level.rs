use crate::domain::BuildTime;
use crate::service::bbox::Bbox;
use crate::service::bsp_builder::{BspTree, Child};
use crate::service::build_report::BuildReport;
use crate::service::level::Level;
use crate::service::partition_picker::DEFAULT_FACTOR;
use crate::service::wad_levels::LevelLumps;

const GLBSP_VER: &str = "2.27";

const LEV_V2_MAGIC: &[u8] = b"gNd2";
const LEV_V5_MAGIC: &[u8] = b"gNd5";

/// The GL lumps of a level (`SaveLevel`).
pub(super) struct GlLevel {
    /// Name and data, in the order of the file.  The first one is the marker.
    pub(super) lumps: Vec<(Vec<u8>, Vec<u8>)>,
}

impl GlLevel {
    pub(super) fn new(
        source: &LevelLumps,
        level: &Level,
        tree: &BspTree,
        time: Option<BuildTime>,
        report: &BuildReport,
    ) -> GlLevel {
        let v5 = needs_v5(level, tree, report);

        if level.num_gl_vert() > 32767 {
            let problem = "Number of GL vertices overflowed the original limit.";
            report.mark_soft_failure(&level.name, problem);
        }
        if !v5 && tree.segs.len() > 32767 {
            let problem = "Number of GL segs overflowed the original limit.";
            report.mark_soft_failure(&level.name, problem);
        }
        if !v5 && tree.subsecs.len() > 32767 {
            let problem = "Number of GL subsectors overflowed the absolute limit.";
            report.mark_hard_failure(&level.name, problem);
        }

        let lumps = vec![
            gl_marker(source, time),
            (b"GL_VERT".to_vec(), gl_vertices(level, v5)),
            (b"GL_SEGS".to_vec(), gl_segs(level, tree, v5)),
            (b"GL_SSECT".to_vec(), gl_subsecs(tree, v5)),
            (b"GL_NODES".to_vec(), gl_nodes(tree, v5)),
            // -JL- Add empty PVS lump
            (b"GL_PVS".to_vec(), Vec::new()),
        ];

        // -JL- Don't touch blockmap and reject if not doing normal nodes
        //
        // EDGE never did normal nodes.  The code which created the blockmap had this
        // comment:
        //
        // -AJA- second phase: compress the blockmap.  We do this by sorting
        //       the blocks, which is a typical way to detect duplicates in
        //       a large list.

        GlLevel { lumps }
    }
}

/// The level is too large for the 16-bit numbers of V2.
fn needs_v5(level: &Level, tree: &BspTree, report: &BuildReport) -> bool {
    let mut v5 = false;
    if level.num_normal_vert > 32767 || level.num_gl_vert() > 32767 {
        v5 = true;
        report.mark_v5_switch(&level.name, "Number of Vertices overflowed the limit.");
    }

    if tree.segs.len() > 65534 {
        v5 = true;
        report.mark_v5_switch(&level.name, "Number of GL segs overflowed the limit.");
    }

    if tree.nodes.len() > 32767 {
        v5 = true;
        report.mark_v5_switch(&level.name, "Number of GL nodes overflowed the limit.");
    }
    v5
}

/// The marker of the level contains keywords, see v5.0 of the specs (`CreateGLMarker` and
/// `AddGLTextLine`).
fn gl_marker(source: &LevelLumps, time: Option<BuildTime>) -> (Vec<u8>, Vec<u8>) {
    let mut text = Vec::new();
    let name = if source.raw_name.len() <= 5 {
        [b"GL_", source.raw_name.as_slice()].concat()
    } else {
        // support for level names longer than 5 letters
        text.extend(b"LEVEL=");
        text.extend(&source.raw_name);
        text.push(b'\n');
        b"GL_LEVEL".to_vec()
    };

    text.extend(format!("BUILDER=glBSP {GLBSP_VER}\n").bytes());
    text.extend(format!("OPTIONS=-v2 -factor {DEFAULT_FACTOR} -f\n").bytes());
    if let Some(time) = time {
        text.extend(format!("TIME={time}\n").bytes());
    }

    let mut checksum = Adler32::default();
    checksum.add_block(source.find("VERTEXES").unwrap_or_default());
    checksum.add_block(source.find("LINEDEFS").unwrap_or_default());
    text.extend(format!("CHECKSUM=0x{:08x}\n", checksum.finish()).bytes());
    (name, text)
}

/// `PutV2Vertices`
fn gl_vertices(level: &Level, v5: bool) -> Vec<u8> {
    let mut lump = if v5 { LEV_V5_MAGIC.to_vec() } else { LEV_V2_MAGIC.to_vec() };
    for vertex in &level.vertices[level.num_normal_vert..] {
        lump.extend(((vertex.x * 65536.0) as i32).to_le_bytes());
        lump.extend(((vertex.y * 65536.0) as i32).to_le_bytes());
    }
    lump
}

/// `PutGLSegs`, or `PutV3Segs` for V5
fn gl_segs(level: &Level, tree: &BspTree, v5: bool) -> Vec<u8> {
    // GL vertices have their own numbers, and the highest bit set
    let vertex_index = |vertex: usize, gl_bit: u32| match vertex.checked_sub(level.num_normal_vert)
    {
        Some(gl_index) => gl_index as u32 | gl_bit,
        None => vertex as u32,
    };

    let mut lump = Vec::new();
    for seg in &tree.segs {
        // 0xFFFF for minisegs
        let linedef = seg.linedef.map_or(0xFFFF, |line| line as u16);
        // all bits are set if there is no partner
        let partner = seg.partner.map_or(u32::MAX, |partner| partner as u32);
        if v5 {
            lump.extend(vertex_index(seg.start, 0x8000_0000).to_le_bytes());
            lump.extend(vertex_index(seg.end, 0x8000_0000).to_le_bytes());
            lump.extend(linedef.to_le_bytes());
            lump.extend(seg.side.to_le_bytes());
            lump.extend(partner.to_le_bytes());
        } else {
            lump.extend((vertex_index(seg.start, 0x8000) as u16).to_le_bytes());
            lump.extend((vertex_index(seg.end, 0x8000) as u16).to_le_bytes());
            lump.extend(linedef.to_le_bytes());
            lump.extend(seg.side.to_le_bytes());
            lump.extend((partner as u16).to_le_bytes());
        }
    }
    lump
}

/// `PutSubsecs`, or `PutV3Subsecs` for V5
fn gl_subsecs(tree: &BspTree, v5: bool) -> Vec<u8> {
    let mut lump = Vec::new();
    // the segs are in the order of the subsectors
    let mut first: u32 = 0;
    for sub in &tree.subsecs {
        if v5 {
            lump.extend(sub.seg_count.to_le_bytes());
            lump.extend(first.to_le_bytes());
        } else {
            lump.extend((sub.seg_count as u16).to_le_bytes());
            lump.extend((first as u16).to_le_bytes());
        }
        first += sub.seg_count;
    }
    lump
}

/// `PutOneNode`, or `PutOneV5Node` for V5
fn gl_nodes(tree: &BspTree, v5: bool) -> Vec<u8> {
    let mut lump = Vec::new();
    for node in &tree.nodes {
        for value in [node.x, node.y, node.dx, node.dy] {
            lump.extend((value as i16).to_le_bytes());
        }
        for (_, bounds) in [&node.right, &node.left] {
            let Bbox { minx, miny, maxx, maxy } = *bounds;
            for value in [maxy, miny, minx, maxx] {
                lump.extend((value as i16).to_le_bytes());
            }
        }
        for (child, _) in [&node.right, &node.left] {
            if v5 {
                let number = match *child {
                    Child::Node(node) => node as u32,
                    Child::Subsec(subsec) => subsec as u32 | 0x8000_0000,
                };
                lump.extend(number.to_le_bytes());
            } else {
                let number = match *child {
                    Child::Node(node) => node as u16,
                    Child::Subsec(subsec) => subsec as u16 | 0x8000,
                };
                lump.extend(number.to_le_bytes());
            }
        }
    }
    lump
}

/// Adler-32 CHECKSUM Code
struct Adler32 {
    s1: u32,
    s2: u32,
}

impl Default for Adler32 {
    fn default() -> Adler32 {
        Adler32 { s1: 1, s2: 0 }
    }
}

impl Adler32 {
    fn add_block(&mut self, data: &[u8]) {
        for &byte in data {
            self.s1 = (self.s1 + u32::from(byte)) % 65521;
            self.s2 = (self.s2 + self.s1) % 65521;
        }
    }

    fn finish(&self) -> u32 {
        (self.s2 << 16) | self.s1
    }
}
