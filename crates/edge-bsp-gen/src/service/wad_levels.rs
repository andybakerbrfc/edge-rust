use log::{debug, info};

use crate::domain::NodeBuildError;
use crate::port::InboundWadPort;
use crate::service::build_report::BuildReport;

const HEADER_SIZE: usize = 12;
const ENTRY_SIZE: usize = 16;
/// So that a damaged header does not need much memory.
const ENTRIES_PER_READ: usize = 1024;

const LEVEL_LUMPS: [&str; 12] = [
    "THINGS",
    "LINEDEFS",
    "SIDEDEFS",
    "VERTEXES",
    "SEGS",
    "SSECTORS",
    "NODES",
    "SECTORS",
    "REJECT",
    "BLOCKMAP",
    "BEHAVIOR", // <-- hexen support
    "SCRIPTS",  // -JL- Lump with script sources
];

const GL_LUMPS: [&str; 5] = [
    "GL_VERT", "GL_SEGS", "GL_SSECT", "GL_NODES",
    "GL_PVS", // -JL- PVS (Potentially Visible Set) lump
];

/// A level of the WAD, with the lumps which belong to it.
pub(super) struct LevelLumps {
    pub(super) raw_name: Vec<u8>,
    lumps: Vec<(Vec<u8>, Vec<u8>)>,
}

impl LevelLumps {
    /// For messages.
    pub(super) fn name(&self) -> String {
        text(&self.raw_name)
    }

    /// Find the level lump with the given name.  `None` if no such lump exists
    /// (`FindLevelLump`).
    pub(super) fn find(&self, name: &str) -> Option<&[u8]> {
        let lump = self.lumps.iter().find(|(lump_name, _)| lump_name == name.as_bytes());
        lump.map(|(_, data)| data.as_slice())
    }
}

/// An entry of the directory.
struct Entry {
    name: Vec<u8>,
    start: u32,
    length: u32,
}

/// Reads all levels (`ReadWadFile`).  Nothing else in the WAD is needed.
pub(super) fn read_levels(
    wad: &dyn InboundWadPort,
    report: &BuildReport,
) -> Result<Vec<LevelLumps>, NodeBuildError> {
    let entries = read_directory(wad)?;
    let level_names = determine_level_names(&entries, report);

    let mut levels: Vec<LevelLumps> = Vec::new();
    let mut in_level = false;
    for entry in &entries {
        // ignore previous GL lump info
        if is_gl_lump_name(&entry.name, &level_names) {
            continue;
        }

        // --- LEVEL MARKERS ---

        // A name that is found twice comes here twice, although the warning says that
        // it is skipped.
        if level_names.contains(&&entry.name) {
            // OK, start a new level
            levels.push(LevelLumps { raw_name: entry.name.clone(), lumps: Vec::new() });
            in_level = true;
            continue;
        }

        // --- LEVEL LUMPS ---

        let is_level_lump = level_lump_index(&entry.name).is_some();
        if let Some(level) = levels.last_mut().filter(|_| in_level) {
            if is_level_lump {
                // check for duplicates
                if level.lumps.iter().any(|(name, _)| *name == entry.name) {
                    report.warn(&format!(
                        "Duplicate entry '{}' ignored in {}",
                        text(&entry.name),
                        level.name()
                    ));
                    continue;
                }
                let data = read_lump_data(wad, entry, &level.name(), report)?;
                level.lumps.push((entry.name.clone(), data));
                continue;
            }

            // OK, non-level lump.  End the previous level.

            in_level = false;
        }

        // --- ORDINARY LUMPS ---

        if is_level_lump {
            report.warn(&format!("Level lump '{}' found outside any level", text(&entry.name)));
        }
    }
    Ok(levels)
}

/// `ReadHeader` and `ReadDirEntry`
fn read_directory(wad: &dyn InboundWadPort) -> Result<Vec<Entry>, NodeBuildError> {
    let mut header = [0; HEADER_SIZE];
    let count = wad.read_at(0, &mut header)?;
    if count < HEADER_SIZE || !matches!(&header[..4], b"IWAD" | b"PWAD") {
        return Err(NodeBuildError::NotAWad);
    }
    // a negative number is the same as zero
    let num_entries = (u32_at(&header, 4) as i32).max(0) as usize;
    let dir_start = u32_at(&header, 8);
    info!("GLBSP: Opened {} file : {}", text(&header[..4]), wad.name());
    debug!("GLBSP: Reading {num_entries} dir entries at 0x{dir_start:X}");

    let mut entries = Vec::new();
    let mut position = u64::from(dir_start);
    while entries.len() < num_entries {
        let wanted = (num_entries - entries.len()).min(ENTRIES_PER_READ);
        let mut raw = vec![0; wanted * ENTRY_SIZE];
        if wad.read_at(position, &mut raw)? < raw.len() {
            return Err(NodeBuildError::BadDirectory);
        }
        position += raw.len() as u64;
        entries.extend(raw.chunks_exact(ENTRY_SIZE).map(|entry| Entry {
            name: entry[8..].iter().copied().take_while(|&c| c != 0).collect(),
            start: u32_at(entry, 0),
            length: u32_at(entry, 4),
        }));
    }
    Ok(entries)
}

/// `DetermineLevelNames`
fn determine_level_names<'a>(entries: &'a [Entry], report: &BuildReport) -> Vec<&'a Vec<u8>> {
    let mut level_names: Vec<&Vec<u8>> = Vec::new();
    for (i, entry) in entries.iter().enumerate() {
        // skip known lumps (these are never valid level names)
        if level_lump_index(&entry.name).is_some() {
            continue;
        }

        // check if the next four lumps after the current lump match the
        // level-lump names. Order doesn't matter, but repeats do.
        let mut matched = Vec::new();
        for next in entries[i + 1..].iter().take(4) {
            match level_lump_index(&next.name) {
                Some(index) if index <= 7 /* SECTORS */ && !matched.contains(&index) => {
                    matched.push(index);
                }
                _ => break,
            }
        }
        if matched.len() != 4 {
            continue;
        }

        // check for duplicate levels (ignored)
        let name = text(&entry.name);
        if level_names.contains(&&entry.name) {
            report.warn(&format!("Level name '{name}' found twice in wad - Skipped"));
            continue;
        }

        // check for long names
        if entry.name.len() > 5 {
            report.warn(&format!("Long level name '{name}' found in wad"));
        }

        level_names.push(&entry.name);
    }
    level_names
}

/// Tests if the entry name is one of the level lumps (`CheckLevelLumpName`).
fn level_lump_index(name: &[u8]) -> Option<usize> {
    LEVEL_LUMPS.iter().position(|lump| lump.as_bytes() == name)
}

/// Tests if the entry name matches GL_ExMy or GL_MAPxx, or one of the
/// GL lump names (`CheckGLLumpName`).
fn is_gl_lump_name(name: &[u8], level_names: &[&Vec<u8>]) -> bool {
    let Some(level) = name.strip_prefix(b"GL_") else {
        return false;
    };
    GL_LUMPS.iter().any(|lump| lump.as_bytes() == name)
        || level_names.iter().any(|level_name| *level_name == level)
}

/// The part of a lump which is missing in the file is zero (`ReadLumpData`).
fn read_lump_data(
    wad: &dyn InboundWadPort,
    entry: &Entry,
    level: &str,
    report: &BuildReport,
) -> Result<Vec<u8>, NodeBuildError> {
    let length = i32::try_from(entry.length).map_err(|_| NodeBuildError::BadLevel {
        level: level.to_owned(),
        reason: format!("Out of memory (cannot allocate {} bytes)", entry.length),
    })?;
    let mut data = vec![0; length as usize];
    if wad.read_at(u64::from(entry.start), &mut data)? < data.len() {
        report.warn(&format!("Trouble reading lump '{}' in {level}", text(&entry.name)));
    }
    Ok(data)
}

fn text(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}

/// WAD files are little-endian on every system.
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("a u32 has 4 bytes"))
}
