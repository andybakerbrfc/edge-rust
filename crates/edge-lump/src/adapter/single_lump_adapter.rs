use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use crate::domain::{ArchiveEntry, LumpData, LumpError, LumpName};
use crate::port::InboundArchivePort;

/// Other files are single lumps with the base filename
///  for the lump name.
pub struct SingleLumpAdapter {
    path: PathBuf,
    file: Mutex<File>,
    entry: ArchiveEntry,
}

impl SingleLumpAdapter {
    pub fn open(path: &Path, name: LumpName) -> Result<SingleLumpAdapter, LumpError> {
        let file = File::open(path)?;
        let size = u32::try_from(file.metadata()?.len()).map_err(|_| LumpError::OutsideFile)?;
        let mut raw_name = [0; 8];
        raw_name[..name.as_bytes().len()].copy_from_slice(name.as_bytes());
        Ok(SingleLumpAdapter {
            path: path.to_owned(),
            file: Mutex::new(file),
            entry: ArchiveEntry { raw_name, size },
        })
    }
}

impl InboundArchivePort for SingleLumpAdapter {
    fn path(&self) -> &Path {
        &self.path
    }

    fn entries(&self) -> &[ArchiveEntry] {
        std::slice::from_ref(&self.entry)
    }

    fn read(&self, index: usize) -> Result<LumpData, LumpError> {
        if index != 0 {
            return Err(LumpError::NoSuchLump);
        }
        LumpData::read_with(self.entry.size as usize, |data| {
            let mut file = self.file.lock().expect("no other reader panicked");
            file.seek(SeekFrom::Start(0))?;
            Ok(file.read_exact(data)?)
        })
    }
}
