//! Helpers used by several test files.
#![allow(dead_code)]

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use edge_lump::domain::{ArchiveEntry, ArchiveKind, LumpData, LumpError, LumpName};
use edge_lump::port::{InboundArchivePort, InboundGlNodesPort};
use edge_lump::service::IndexedLumpService;

pub fn name(text: &str) -> LumpName {
    LumpName::new(text).unwrap()
}

/// The bytes of a WAD file with these lumps.
pub fn wad(lumps: &[(&str, &[u8])]) -> Vec<u8> {
    let mut data: Vec<u8> = Vec::new();
    let mut directory: Vec<u8> = Vec::new();
    for (name, contents) in lumps {
        let mut raw_name = [0; 8];
        raw_name[..name.len()].copy_from_slice(name.as_bytes());
        directory.extend((12 + data.len() as u32).to_le_bytes());
        directory.extend((contents.len() as u32).to_le_bytes());
        directory.extend(raw_name);
        data.extend(*contents);
    }
    let mut file = b"PWAD".to_vec();
    file.extend((lumps.len() as u32).to_le_bytes());
    file.extend((12 + data.len() as u32).to_le_bytes());
    file.extend(data);
    file.extend(directory);
    file
}

/// A file which is deleted at the end of the test.
pub struct TempFile(pub PathBuf);

impl TempFile {
    /// Each test needs its own `name`.
    pub fn new(name: &str, contents: &[u8]) -> TempFile {
        let path = std::env::temp_dir().join(format!("edge-lump-{}-{name}", std::process::id()));
        std::fs::write(&path, contents).unwrap();
        TempFile(path)
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A directory which is deleted at the end of the test.
pub struct TempDir(pub PathBuf);

impl TempDir {
    /// Each test needs its own `name`.
    pub fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!("edge-lump-{}-{name}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// An archive in memory.
pub struct FakeArchive {
    path: PathBuf,
    entries: Vec<ArchiveEntry>,
    contents: Vec<Vec<u8>>,
}

impl FakeArchive {
    pub fn new(path: &str, lumps: Lumps) -> Box<FakeArchive> {
        let entry = |(name, text): &(&str, &str)| {
            let mut raw_name = [0; 8];
            raw_name[..name.len()].copy_from_slice(name.as_bytes());
            ArchiveEntry { raw_name, size: text.len() as u32 }
        };
        Box::new(FakeArchive {
            path: path.into(),
            entries: lumps.iter().map(entry).collect(),
            contents: lumps.iter().map(|(_, text)| text.as_bytes().to_vec()).collect(),
        })
    }
}

impl InboundArchivePort for FakeArchive {
    fn path(&self) -> &Path {
        &self.path
    }

    fn entries(&self) -> &[ArchiveEntry] {
        &self.entries
    }

    fn read(&self, index: usize) -> Result<LumpData, LumpError> {
        Ok(LumpData::from(&self.contents[index][..]))
    }
}

/// Names and contents.
pub type Lumps<'a> = &'a [(&'a str, &'a str)];

/// GL nodes with these lumps for every WAD.  Remembers the WADs.
#[derive(Default)]
pub struct FakeGlNodes<'a> {
    pub lumps: Lumps<'a>,
    pub opened: RefCell<Vec<PathBuf>>,
}

impl InboundGlNodesPort for FakeGlNodes<'_> {
    fn open(&self, wad: &Path) -> Result<Box<dyn InboundArchivePort>, LumpError> {
        self.opened.borrow_mut().push(wad.to_owned());
        Ok(FakeArchive::new("nodes.gwa", self.lumps))
    }
}

/// The archives are called `0.wad`, `1.wad` and so on.
pub fn service_with_nodes(
    archives: &[(ArchiveKind, Lumps)],
    gl_nodes: &dyn InboundGlNodesPort,
) -> Result<IndexedLumpService, LumpError> {
    let open = |(i, (kind, lumps)): (usize, &(ArchiveKind, Lumps))| {
        (*kind, FakeArchive::new(&format!("{i}.wad"), lumps) as Box<dyn InboundArchivePort>)
    };
    IndexedLumpService::new(archives.iter().enumerate().map(open).collect(), gl_nodes)
}

pub fn service(archives: &[(ArchiveKind, Lumps)]) -> IndexedLumpService {
    service_with_nodes(archives, &FakeGlNodes::default()).unwrap()
}
