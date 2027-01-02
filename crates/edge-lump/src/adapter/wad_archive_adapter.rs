use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::domain::{ArchiveEntry, LumpData, LumpError};
use crate::port::InboundArchivePort;

const HEADER_SIZE: usize = 12;
const ENTRY_SIZE: usize = 16;

/// Files with a .wad extension are wadlink files
///  with multiple lumps.
///
/// It stays open, so that replacing the file on disk during the
/// game does no harm.
pub struct WadArchiveAdapter {
    path: PathBuf,
    // locked because reading moves the file position
    file: Mutex<File>,
    file_size: u64,
    entries: Vec<ArchiveEntry>,
    positions: Vec<u32>,
    directory_hash: [u8; 16],
}

impl WadArchiveAdapter {
    pub fn open(path: &Path) -> Result<WadArchiveAdapter, LumpError> {
        let mut file = File::open(path)?;
        let file_size = file.metadata()?.len();
        if file_size < HEADER_SIZE as u64 {
            return Err(LumpError::NotAWad);
        }

        // wad header
        let mut header = [0; HEADER_SIZE];
        file.read_exact(&mut header)?;
        // Homebrew levels? (PWAD)
        if !matches!(&header[..4], b"IWAD" | b"PWAD") {
            return Err(LumpError::NotAWad);
        }
        let directory_size = u64::from(u32_at(&header, 4)) * ENTRY_SIZE as u64;
        let directory_start = u64::from(u32_at(&header, 8));
        if directory_start + directory_size > file_size {
            return Err(LumpError::BadDirectory);
        }

        let mut directory = vec![0; directory_size as usize];
        file.seek(SeekFrom::Start(directory_start))?;
        file.read_exact(&mut directory)?;

        let (entries, positions) = directory
            .chunks_exact(ENTRY_SIZE)
            .map(|raw| {
                let raw_name = raw[8..].try_into().expect("the name has 8 bytes");
                (ArchiveEntry { raw_name, size: u32_at(raw, 4) }, u32_at(raw, 0))
            })
            .unzip();
        Ok(WadArchiveAdapter {
            path: path.to_owned(),
            file: Mutex::new(file),
            file_size,
            entries,
            positions,
            // compute MD5 hash over wad directory
            directory_hash: md5::compute(&directory).0,
        })
    }

    /// MD5 hash of the contents of the WAD directory.
    pub fn directory_hash(&self) -> [u8; 16] {
        self.directory_hash
    }
}

impl InboundArchivePort for WadArchiveAdapter {
    fn path(&self) -> &Path {
        &self.path
    }

    fn entries(&self) -> &[ArchiveEntry] {
        &self.entries
    }

    fn read(&self, index: usize) -> Result<LumpData, LumpError> {
        let entry = self.entries.get(index).ok_or(LumpError::NoSuchLump)?;
        // markers can have any position
        if entry.size == 0 {
            return Ok(LumpData::from(&[][..]));
        }
        let position = u64::from(self.positions[index]);
        if position + u64::from(entry.size) > self.file_size {
            return Err(LumpError::OutsideFile);
        }

        LumpData::read_with(entry.size as usize, |data| {
            let mut file = self.file.lock().expect("no other reader panicked");
            file.seek(SeekFrom::Start(position))?;
            Ok(file.read_exact(data)?)
        })
    }
}

/// WAD files are little-endian on every system.
fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("a u32 has 4 bytes"))
}
