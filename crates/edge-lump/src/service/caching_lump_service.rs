use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use super::lump_service::LumpService;
use crate::domain::{
    ArchiveKind, LumpData, LumpError, LumpId, LumpInfo, LumpList, LumpName, TextureLumps,
};

/// Keeps lumps in memory up to a limit, so that they are not read again.  This
/// replaces the cache of the C++ version, which never freed a lump.
///
/// When a new lump does not fit, those which were not read for the longest time
/// are freed.  A lump in use is never freed, even if the limit is exceeded.  So
/// everybody who uses a lump at the same time has the same data.
///
/// Everything else is passed on to another service.
pub struct CachingLumpService<S: LumpService> {
    lumps: S,
    limit: usize,
    cache: Mutex<Cache>,
}

#[derive(Default)]
struct Cache {
    entries: HashMap<LumpId, Entry>,
    /// The lumps by the number of their last read, so the oldest is first.
    by_age: BTreeMap<u64, LumpId>,
    /// The number of reads so far.
    reads: u64,
    /// The size of all entries in bytes.
    size: usize,
}

struct Entry {
    data: LumpData,
    last_read: u64,
}

impl Cache {
    fn get(&mut self, id: LumpId) -> Option<LumpData> {
        let entry = self.entries.get_mut(&id)?;
        self.by_age.remove(&entry.last_read);
        self.reads += 1;
        entry.last_read = self.reads;
        self.by_age.insert(self.reads, id);
        Some(entry.data.clone())
    }

    fn insert(&mut self, id: LumpId, data: LumpData) {
        self.reads += 1;
        self.size += data.len();
        self.by_age.insert(self.reads, id);
        self.entries.insert(
            id,
            Entry {
                data,
                last_read: self.reads,
            },
        );
    }

    /// Frees the oldest lumps which nobody uses, until `len` bytes more fit.
    fn make_room(&mut self, len: usize, limit: usize) {
        let mut excess = (self.size + len).saturating_sub(limit);
        if excess == 0 {
            return;
        }
        let Cache {
            entries,
            by_age,
            size,
            ..
        } = self;
        by_age.retain(|_, id| {
            let data = &entries[id].data;
            if excess == 0 || !data.is_unused() {
                return true;
            }
            excess = excess.saturating_sub(data.len());
            *size -= data.len();
            entries.remove(id);
            false
        });
    }
}

impl<S: LumpService> CachingLumpService<S> {
    /// `limit` is in bytes.  With 0, only lumps in use are kept.
    pub fn new(lumps: S, limit: usize) -> CachingLumpService<S> {
        CachingLumpService {
            lumps,
            limit,
            cache: Mutex::default(),
        }
    }

    /// Can this lump be read without the file?
    pub fn is_cached(&self, id: LumpId) -> bool {
        self.cache().entries.contains_key(&id)
    }

    fn cache(&self) -> MutexGuard<'_, Cache> {
        self.cache.lock().expect("no other reader panicked")
    }
}

impl<S: LumpService> LumpService for CachingLumpService<S> {
    fn lumps(&self) -> &[LumpInfo] {
        self.lumps.lumps()
    }

    fn find(&self, name: LumpName) -> Option<LumpId> {
        self.lumps.find(name)
    }

    fn find_graphic(&self, name: LumpName) -> Option<LumpId> {
        self.lumps.find_graphic(name)
    }

    fn find_patch(&self, name: LumpName) -> Option<LumpId> {
        self.lumps.find_patch(name)
    }

    fn archive_count(&self) -> usize {
        self.lumps.archive_count()
    }

    fn archive_path(&self, archive: usize) -> &Path {
        self.lumps.archive_path(archive)
    }

    fn archive_kind(&self, archive: usize) -> ArchiveKind {
        self.lumps.archive_kind(archive)
    }

    fn list(&self, archive: usize, list: LumpList) -> &[LumpId] {
        self.lumps.list(archive, list)
    }

    fn level_markers(&self, archive: usize) -> &[LumpId] {
        self.lumps.level_markers(archive)
    }

    fn find_flat_sequence(&self, start: LumpName, end: LumpName) -> Option<&[LumpId]> {
        self.lumps.find_flat_sequence(start, end)
    }

    fn texture_lumps(&self, archive: usize) -> TextureLumps {
        self.lumps.texture_lumps(archive)
    }

    fn palette_for(&self, id: LumpId) -> Option<LumpId> {
        self.lumps.palette_for(id)
    }

    fn read(&self, id: LumpId) -> Result<LumpData, LumpError> {
        if let Some(data) = self.cache().get(id) {
            return Ok(data);
        }
        // Not locked while reading.
        let data = self.lumps.read(id)?;
        let mut cache = self.cache();
        // Another thread may have read the same lump at once.  Everybody has to
        // use the same data.
        if let Some(earlier) = cache.get(id) {
            return Ok(earlier);
        }
        cache.make_room(data.len(), self.limit);
        cache.insert(id, data.clone());
        Ok(data)
    }
}
