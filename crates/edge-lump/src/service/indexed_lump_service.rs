use std::cmp::Reverse;
use std::collections::HashMap;
use std::path::Path;

use log::info;

use super::level_markers::{find_level_markers, has_internal_gl_nodes};
use super::lump_service::LumpService;
use super::open_lists::OpenLists;
use crate::domain::{
    ArchiveKind, LumpData, LumpError, LumpId, LumpInfo, LumpKind, LumpList, LumpName, TextureLumps,
};
use crate::port::{InboundArchivePort, InboundGlNodesPort};

/// Reads all directories at the start, and keeps an index of the names.
#[derive(Default)]
pub struct IndexedLumpService {
    archives: Vec<Archive>,
    lumps: Vec<LumpInfo>,
    by_name: HashMap<LumpName, Rank>,
    patches: HashMap<LumpName, Rank>,
    graphics: HashMap<LumpName, LumpId>,
}

struct Archive {
    port: Box<dyn InboundArchivePort>,
    kind: ArchiveKind,
    first_lump: usize,
    /// lists for sprites, flats, patches (stuff between markers)
    lists: [Vec<LumpId>; LumpList::COUNT],
    level_markers: Vec<LumpId>,
    /// texture information
    wadtex: TextureLumps,
}

/// Decides between lumps with the same name: the highest one is found.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    /// This is closely related to the archive, with some tweaks for
    /// handling GWA files (especially dynamic ones).
    sort_index: usize,
    /// For sorting, this is the least
    /// significant aspect (but still necessary).
    kind: LumpKind,
    id: LumpId,
}

impl IndexedLumpService {
    /// Archives must be in the order of loading.
    ///
    /// Lump names can appear multiple times.
    /// The name searcher looks backwards, so a later file
    ///   does override all earlier ones.
    ///
    /// `gl_nodes` is used for WADs with levels which do not contain the GL
    /// nodes themselves.
    pub fn new(
        archives: Vec<(ArchiveKind, Box<dyn InboundArchivePort>)>,
        gl_nodes: &dyn InboundGlNodesPort,
    ) -> Result<IndexedLumpService, LumpError> {
        let mut service = IndexedLumpService::default();
        for (kind, port) in archives {
            let path = port.path().to_owned();
            let archive = service.archives.len();
            let has_all_gl_nodes = service.add(kind, port, archive);

            // -AJA- 1999/12/25: What did Santa bring EDGE ?  Just some support
            //       for "GWA" files (part of the "GL-Friendly Nodes" specs).
            if matches!(kind, ArchiveKind::Main | ArchiveKind::AddOn) && !has_all_gl_nodes {
                let gwa = gl_nodes
                    .open(&path)
                    .map_err(|e| LumpError::GlNodes { wad: path, reason: Box::new(e) })?;
                service.add(ArchiveKind::GlNodes, gwa, archive);
            }
        }
        Ok(service)
    }

    /// Returns false if there are levels without GL nodes.
    ///
    /// -AJA- New `dyn_index' parameter -- this is for adding GWA files
    ///       which have been built by the GLBSP plugin.  Nothing else is
    ///       supported, e.g. wads with textures/sprites/DDF/RTS.
    ///
    /// Here this is `sort_index`: the number of the archive, or the
    /// file number of the wad which the GWA is a companion for.
    fn add(
        &mut self,
        archive_kind: ArchiveKind,
        port: Box<dyn InboundArchivePort>,
        sort_index: usize,
    ) -> bool {
        info!("  Adding {}", port.path().display());

        let archive = self.archives.len();
        let first_lump = self.lumps.len();

        // reset the sprite/flat/patch list stuff
        let mut open_lists = OpenLists::default();
        let mut lists: [Vec<LumpId>; LumpList::COUNT] = Default::default();
        let mut wadtex = TextureLumps::default();

        // Fill in lumpinfo
        for entry in port.entries() {
            let lump = open_lists.classify(entry, archive_kind);
            let id = LumpId(self.lumps.len());
            for list in lump.lists {
                lists[list as usize].push(id);
            }
            if lump.kind == LumpKind::TextureData {
                match lump.name.as_bytes() {
                    b"PLAYPAL" => wadtex.palette = Some(id),
                    b"PNAMES" => wadtex.pnames = Some(id),
                    b"TEXTURE1" => wadtex.texture1 = Some(id),
                    _ => wadtex.texture2 = Some(id),
                }
            }
            self.add_to_index(lump.name, Rank { sort_index, kind: lump.kind, id });
            self.lumps.push(LumpInfo { name: lump.name, kind: lump.kind, size: entry.size, archive });
        }
        // check for unclosed sprite/flat/patch lists
        open_lists.warn_if_open(port.path());

        // Put the sprite list in sorted order (of name), required by
        // R_InitSprites (speed optimisation).
        lists[LumpList::Sprites as usize].sort_by_key(|&id| (self.lumps[id.0].name, Reverse(id)));

        let names: Vec<LumpName> = self.lumps[first_lump..].iter().map(|l| l.name).collect();
        let markers = find_level_markers(port.entries(), &names);
        let has_all_gl_nodes = markers.is_empty() || has_internal_gl_nodes(&markers, &names);
        let level_markers = markers.iter().map(|index| LumpId(first_lump + index)).collect();

        self.archives.push(Archive {
            port,
            kind: archive_kind,
            first_lump,
            lists,
            level_markers,
            wadtex,
        });
        has_all_gl_nodes
    }

    /// This replaces SortLumps, which "makes sure that entries with
    /// the same name all refer to the same lump (prefering lumps in
    /// later WADs over those in earlier ones)".
    ///
    /// -AJA- 2000/10/14: simplified.
    fn add_to_index(&mut self, name: LumpName, rank: Rank) {
        // sort it, primarily by increasing name, secondly by decreasing
        // file number, thirdly by the lump type.
        let keep_best = |index: &mut HashMap<LumpName, Rank>| {
            let found = index.entry(name).or_insert(rank);
            *found = rank.max(*found);
        };
        keep_best(&mut self.by_name);

        // allow LMKIND_Normal to support patches outside of the
        // P_START/END markers.  We especially want to disallow
        // flat and colourmap lumps.
        if matches!(rank.kind, LumpKind::Normal | LumpKind::Sprite | LumpKind::Patch) {
            keep_best(&mut self.patches);
            // the last one is used, as when searching backwards
            self.graphics.insert(name, rank.id);
        }
    }
}

impl LumpService for IndexedLumpService {
    fn lumps(&self) -> &[LumpInfo] {
        &self.lumps
    }

    fn find(&self, name: LumpName) -> Option<LumpId> {
        self.by_name.get(&name).map(|rank| rank.id)
    }

    fn find_graphic(&self, name: LumpName) -> Option<LumpId> {
        self.graphics.get(&name).copied()
    }

    fn find_patch(&self, name: LumpName) -> Option<LumpId> {
        self.patches.get(&name).map(|rank| rank.id)
    }

    fn archive_count(&self) -> usize {
        self.archives.len()
    }

    fn archive_path(&self, archive: usize) -> &Path {
        self.archives[archive].port.path()
    }

    fn archive_kind(&self, archive: usize) -> ArchiveKind {
        self.archives[archive].kind
    }

    fn list(&self, archive: usize, list: LumpList) -> &[LumpId] {
        &self.archives[archive].lists[list as usize]
    }

    fn level_markers(&self, archive: usize) -> &[LumpId] {
        &self.archives[archive].level_markers
    }

    fn find_flat_sequence(&self, start: LumpName, end: LumpName) -> Option<&[LumpId]> {
        self.archives.iter().rev().find_map(|archive| {
            let flats = &archive.lists[LumpList::Flats as usize];
            let has_name = |name| move |id: &LumpId| self.lumps[id.0].name == name;

            // look for start name
            let first = flats.iter().position(has_name(start))?;
            // look for end name
            let count = flats[first + 1..].iter().position(has_name(end))? + 2;
            Some(&flats[first..first + count])
        })
    }

    fn texture_lumps(&self, archive: usize) -> TextureLumps {
        let mut result = self.archives[archive].wadtex;

        // find an earlier PNAMES lump when missing.
        // Ditto for palette.
        if result.texture1.is_some() || result.texture2.is_some() {
            // As in the C++ code, this does not look in the first archive.
            let earlier = || self.archives[..=archive].iter().skip(1).rev().map(|a| a.wadtex);
            result.pnames = result.pnames.or_else(|| earlier().find_map(|w| w.pnames));
            result.palette = result.palette.or_else(|| earlier().find_map(|w| w.palette));
        }
        result
    }

    fn palette_for(&self, id: LumpId) -> Option<LumpId> {
        // the first datafile which contains a PLAYPAL lump
        let palette_datafile = self.archives.iter().position(|a| a.wadtex.palette.is_some())?;

        // NOTE 2: the palette_datafile stuff is there so we always return -1
        // for the "GLOBAL" palette.
        let archives = self.archives.get(palette_datafile + 1..=self.lumps[id.0].archive)?;
        archives
            .iter()
            .rev()
            .filter(|archive| archive.kind != ArchiveKind::SingleLump)
            .find_map(|archive| archive.wadtex.palette)
    }

    fn read(&self, id: LumpId) -> Result<LumpData, LumpError> {
        let info = self.lumps.get(id.0).ok_or(LumpError::NoSuchLump)?;
        let archive = &self.archives[info.archive];
        archive.port.read(id.0 - archive.first_lump)
    }
}
