//! Helpers for several test files.
#![allow(dead_code)] // not every test file needs all of them

use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use edge_bsp_gen::domain::{BuildTime, NodeBuildError};
use edge_bsp_gen::port::{InboundClockPort, InboundWadPort, OutboundGwaPort, OutboundProgressPort};
use edge_bsp_gen::service::{NodeBuilderService, SuperblockNodeBuilderService};

/// A WAD in memory.
pub struct MemoryWad(pub Vec<u8>);

impl InboundWadPort for MemoryWad {
    fn name(&self) -> String {
        "/wads/TEST.WAD".to_owned()
    }

    fn read_at(&self, position: u64, buffer: &mut [u8]) -> io::Result<usize> {
        let start = (position as usize).min(self.0.len());
        let count = buffer.len().min(self.0.len() - start);
        buffer[..count].copy_from_slice(&self.0[start..start + count]);
        Ok(count)
    }
}

/// Remembers what was written.
#[derive(Default)]
pub struct MemoryGwa(pub RefCell<Option<Vec<u8>>>);

impl OutboundGwaPort for MemoryGwa {
    fn name(&self) -> String {
        "TEST.gwa".to_owned()
    }

    fn write(&self, data: &[u8]) -> io::Result<()> {
        *self.0.borrow_mut() = Some(data.to_vec());
        Ok(())
    }
}

/// Always the same time.
pub struct FixedClock(pub Option<BuildTime>);

impl InboundClockPort for FixedClock {
    fn now(&self) -> Option<BuildTime> {
        self.0
    }
}

/// Remembers all messages and percentages.
#[derive(Clone, Default)]
pub struct RecordedProgress {
    pub messages: Rc<RefCell<Vec<String>>>,
    pub percentages: Rc<RefCell<Vec<i32>>>,
}

impl OutboundProgressPort for RecordedProgress {
    fn message(&self, text: &str) {
        self.messages.borrow_mut().push(text.to_owned());
    }

    fn progress(&self, percent: i32) {
        self.percentages.borrow_mut().push(percent);
    }
}

pub const TIME: BuildTime =
    BuildTime { year: 2027, month: 1, day: 2, hour: 3, minute: 4, second: 5 };

/// The GWA file for a WAD, built at [`TIME`].
pub fn build(wad: Vec<u8>) -> Result<Vec<u8>, NodeBuildError> {
    let clock = Box::new(FixedClock(Some(TIME)));
    let service = SuperblockNodeBuilderService::new(clock, Box::<RecordedProgress>::default());
    let gwa = MemoryGwa::default();
    let result = service.build(&MemoryWad(wad), &gwa);
    let written = gwa.0.take();
    assert_eq!(result.is_ok(), written.is_some());
    result.map(|()| written.unwrap())
}

/// A WAD with these lumps.
pub fn wad(lumps: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut file = vec![0; 12];
    let mut directory = Vec::new();
    for (name, data) in lumps {
        directory.extend((file.len() as u32).to_le_bytes());
        directory.extend((data.len() as u32).to_le_bytes());
        let mut raw_name = [0; 8];
        raw_name[..name.len()].copy_from_slice(name.as_bytes());
        directory.extend(raw_name);
        file.extend(data);
    }
    let dir_start = file.len() as u32;
    file[..4].copy_from_slice(b"PWAD");
    file[4..8].copy_from_slice(&(lumps.len() as u32).to_le_bytes());
    file[8..12].copy_from_slice(&dir_start.to_le_bytes());
    file.extend(directory);
    file
}

/// The lumps of a WAD: names and data.
pub fn lumps_of(file: &[u8]) -> Vec<(String, Vec<u8>)> {
    let u32_at = |at: usize| u32::from_le_bytes(file[at..at + 4].try_into().unwrap()) as usize;
    file[u32_at(8)..]
        .chunks_exact(16)
        .enumerate()
        .map(|(i, entry)| {
            let at = u32_at(8) + i * 16;
            let (start, length) = (u32_at(at), u32_at(at + 4));
            let name = entry[8..].iter().take_while(|&&c| c != 0).map(|&c| c as char).collect();
            (name, file[start..start + length].to_vec())
        })
        .collect()
}

/// A level under construction.
#[derive(Clone, Default)]
pub struct TestLevel {
    pub vertices: Vec<(i16, i16)>,
    pub sector_tags: Vec<i16>,
    pub sides: Vec<u16>,
    pub lines: Vec<TestLine>,
    /// x, y and type
    pub things: Vec<(i16, i16, u16)>,
    pub hexen: bool,
}

#[derive(Clone, Copy)]
pub struct TestLine {
    pub start: u16,
    pub end: u16,
    pub two_sided: bool,
    pub kind: u16,
    pub tag: i16,
    pub right: u16,
    pub left: u16,
}

impl TestLevel {
    /// A room with one sector.  The corners must be in clockwise order.
    pub fn room(corners: &[(i16, i16)]) -> TestLevel {
        let mut level = TestLevel {
            vertices: corners.to_vec(),
            sector_tags: vec![0],
            things: vec![(0, 0, 1)],
            ..TestLevel::default()
        };
        for i in 0..corners.len() {
            level.add_line(i as u16, ((i + 1) % corners.len()) as u16, Some(0), None);
        }
        level
    }

    /// A line with new sides in these sectors.
    pub fn add_line(&mut self, start: u16, end: u16, right: Option<u16>, left: Option<u16>) {
        let mut side = |sector: Option<u16>| {
            sector.map_or(0xFFFF, |sector| {
                self.sides.push(sector);
                self.sides.len() as u16 - 1
            })
        };
        let (right, left) = (side(right), side(left));
        let two_sided = left != 0xFFFF;
        self.lines.push(TestLine { start, end, two_sided, kind: 0, tag: 0, right, left });
    }

    /// The lumps, with an empty marker first.
    pub fn lumps(&self, name: &'static str) -> Vec<(&'static str, Vec<u8>)> {
        let mut things = Vec::new();
        for &(x, y, kind) in &self.things {
            let values: Vec<u16> = if self.hexen {
                vec![0, x as u16, y as u16, 0, 0, kind, 7, 0, 0, 0]
            } else {
                vec![x as u16, y as u16, 0, kind, 7]
            };
            things.extend(values.iter().flat_map(|v| v.to_le_bytes()));
        }
        let mut lines = Vec::new();
        for line in &self.lines {
            let flags = if line.two_sided { 4 } else { 1 };
            let mut values = vec![line.start, line.end, flags, line.kind];
            values.extend(if self.hexen { vec![0, 0] } else { vec![line.tag as u16] });
            values.extend([line.right, line.left]);
            lines.extend(values.iter().flat_map(|v| v.to_le_bytes()));
        }
        let mut sides = Vec::new();
        for sector in &self.sides {
            sides.extend([0; 4]);
            sides.extend(b"-\0\0\0\0\0\0\0-\0\0\0\0\0\0\0STARTAN3");
            sides.extend(sector.to_le_bytes());
        }
        let vertices =
            self.vertices.iter().flat_map(|&(x, y)| [x.to_le_bytes(), y.to_le_bytes()]);
        let mut sectors = Vec::new();
        for tag in &self.sector_tags {
            sectors.extend([0, 0, 128, 0]);
            sectors.extend(b"FLOOR4_8CEIL3_5\0\xA0\0\0\0");
            sectors.extend(tag.to_le_bytes());
        }
        let mut lumps = vec![
            (name, Vec::new()),
            ("THINGS", things),
            ("LINEDEFS", lines),
            ("SIDEDEFS", sides),
            ("VERTEXES", vertices.flatten().collect()),
            ("SECTORS", sectors),
        ];
        if self.hexen {
            lumps.push(("BEHAVIOR", vec![1]));
        }
        lumps
    }

    pub fn wad(&self) -> Vec<u8> {
        wad(&self.lumps("MAP01"))
    }
}

/// Simple random numbers, which are the same everywhere.
pub struct Random(pub u64);

impl Random {
    pub fn below(&mut self, limit: u32) -> u32 {
        // the constants of Knuth's MMIX
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) % u64::from(limit)) as u32
    }

    fn one_in(&mut self, n: u32) -> bool {
        self.below(n) == 0
    }
}

/// A random level.  Some have rooms, others only random lines.
pub fn random_level(seed: u64) -> TestLevel {
    let mut random = Random(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let mut level = TestLevel { hexen: seed % 4 == 3, ..TestLevel::default() };
    if seed % 5 == 4 {
        add_random_lines(&mut level, &mut random);
    } else {
        add_grid(&mut level, &mut random, 9);
    }

    let (kinds, types): (&[u16], &[u16]) = if level.hexen {
        (&[0, 0, 0, 0, 1, 5, 80], &[1, 3000, 3001, 3002, 3001, 9])
    } else {
        (&[0, 0, 97, 11], &[1, 2, 3001])
    };
    for line in &mut level.lines {
        line.kind = kinds[random.below(kinds.len() as u32) as usize];
    }
    let zdoom = random.one_in(3);
    for _ in 0..random.below(12) {
        let (x, y) = level.vertices[random.below(level.vertices.len() as u32) as usize];
        let near = |value: i16, random: &mut Random| {
            value.saturating_add(random.below(160) as i16 - 80)
        };
        let mut kind = types[random.below(types.len() as u32) as usize];
        if zdoom && kind > 3000 {
            kind += 6300;
        }
        level.things.push((near(x, &mut random), near(y, &mut random), kind));
    }
    level
}

/// Cells with uneven corners.  Neighbours often have different sectors.
pub fn add_grid(level: &mut TestLevel, random: &mut Random, max_size: u32) {
    let (width, height) = (1 + random.below(max_size), 1 + random.below(max_size));
    let cell = [16, 64, 128, 500][random.below(4) as usize];
    let jitter = [1, 1, 2, 9, 40, 200][random.below(6) as usize];
    for y in 0..=height {
        for x in 0..=width {
            let mut place = |i: u32| (i * cell + random.below(jitter)) as i16 - 700;
            let (x, y) = (place(x), place(y));
            level.vertices.push((x, y));
        }
    }
    let sectors = 1 + random.below(width * height);
    for _ in 0..sectors {
        level.sector_tags.push(if random.one_in(12) { 900 + random.below(110) as i16 } else { 0 });
    }
    // some cells are solid
    let cells: Vec<Option<u16>> = (0..width * height)
        .map(|_| (!random.one_in(6)).then(|| random.below(sectors) as u16))
        .collect();
    let cell_at = |x: i32, y: i32| {
        let inside = (0..width as i32).contains(&x) && (0..height as i32).contains(&y);
        if inside { cells[(y * width as i32 + x) as usize] } else { None }
    };
    let corner = |x: i32, y: i32| (y * (width as i32 + 1) + x) as u16;
    for y in 0..=height as i32 {
        for x in 0..=width as i32 {
            // to the right: the cell below is on the right side
            if x < width as i32 {
                add_wall(level, random, corner(x, y), corner(x + 1, y), [
                    cell_at(x, y - 1),
                    cell_at(x, y),
                ]);
            }
            // up
            if y < height as i32 {
                add_wall(level, random, corner(x, y), corner(x, y + 1), [
                    cell_at(x, y),
                    cell_at(x - 1, y),
                ]);
            }
        }
    }
    if level.lines.is_empty() {
        level.add_line(0, 1, Some(0), None);
    }
}

fn add_wall(
    level: &mut TestLevel,
    random: &mut Random,
    start: u16,
    end: u16,
    [right, left]: [Option<u16>; 2],
) {
    // most walls inside a sector are left out, the others refer to themselves
    if right == left && (right.is_none() || !random.one_in(4)) {
        return;
    }
    match (right, left) {
        (None, left) => level.add_line(end, start, left, None),
        _ => level.add_line(start, end, right, left),
    }
    let index = level.lines.len() - 1;
    if random.one_in(25) {
        level.lines[index].tag = 890 + random.below(120) as i16;
    }
    if random.one_in(30) {
        // the same line again, sometimes in the other direction
        let mut copy = level.lines[index];
        if random.one_in(2) {
            (copy.start, copy.end) = (copy.end, copy.start);
        }
        level.lines.push(copy);
    }
    if random.one_in(120) {
        // mistakes
        match random.below(6) {
            0 => level.lines[index].right = 0xFFFF,
            1 => level.lines[index].left = 0xFFFF,
            2 => level.lines[index].left = 0xFFF0,
            3 => level.lines[index].end = start,
            4 => level.lines[index].two_sided ^= true,
            _ => *level.sides.last_mut().unwrap() = 0xFFFF,
        }
    }
}

fn add_random_lines(level: &mut TestLevel, random: &mut Random) {
    let size = [100, 1000, 20000, 65000][random.below(4) as usize];
    let count = 3 + random.below(20);
    for _ in 0..count {
        let mut place = || (random.below(size) as i32 - size as i32 / 2) as i16;
        level.vertices.push((place(), place()));
    }
    level.sector_tags = vec![0; 1 + random.below(4) as usize];
    for _ in 0..1 + random.below(40) {
        let sector = |random: &mut Random, count: usize| Some(random.below(count as u32) as u16);
        let right = sector(random, level.sector_tags.len());
        let left = sector(random, level.sector_tags.len()).filter(|_| random.one_in(2));
        let (start, end) = (random.below(count) as u16, random.below(count) as u16);
        level.add_line(start, end, right, left);
    }
}

/// So large that the format V5 is necessary.
pub fn huge_level() -> TestLevel {
    let mut level = TestLevel { things: vec![(0, 0, 1)], ..TestLevel::default() };
    let size: u16 = 182;
    for y in 0..=size {
        for x in 0..=size {
            let (x, y) = (i32::from(x), i32::from(y));
            // not straight, so that segs are split
            let (bend_x, bend_y) = ((y * 7) % 11, (x * 5) % 13);
            level.vertices.push(((x * 64 - 5000 + bend_x) as i16, (y * 64 - 5000 + bend_y) as i16));
        }
    }
    level.sector_tags = vec![0, 0];
    level.sides = vec![0, 1];
    for y in 0..size {
        for x in 0..size {
            let corner = y * (size + 1) + x;
            for end in [corner + 1, corner + size + 1] {
                level.lines.push(TestLine {
                    start: corner,
                    end,
                    two_sided: true,
                    kind: 0,
                    tag: 0,
                    right: (x + y) % 2,
                    left: (x + y + 1) % 2,
                });
            }
        }
    }
    level
}

/// Changes, removes or adds bytes and lumps.
pub fn damage(mut file: Vec<u8>, seed: u64) -> Vec<u8> {
    let mut random = Random(seed ^ 0x5DEE_CE66);
    match random.below(6) {
        0 => file.truncate(random.below(file.len() as u32) as usize),
        1 => {
            // an entry of the directory
            let start = u32::from_le_bytes(file[8..12].try_into().unwrap()) as usize;
            let at = start + random.below((file.len() - start) as u32) as usize;
            file[at] ^= 1 << random.below(8);
        }
        2 => {
            let at = random.below(12) as usize;
            file[at] = random.below(256) as u8;
        }
        _ => {
            for _ in 0..1 + random.below(4) {
                let at = 12 + random.below(file.len() as u32 - 12) as usize;
                file[at] = random.below(256) as u8;
            }
        }
    }
    file
}

/// FNV-1a, to compare files with recorded ones.
pub fn hash(data: &[u8]) -> u64 {
    data.iter().fold(0xCBF2_9CE4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    })
}
