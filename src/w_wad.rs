//! Lets the C++ code find and read lumps with the crate `edge-lump`.
//!
//! The functions with a name starting with `W_` have the same name in
//! `cpp/src/w_wad.h`, which declares all functions of the last section.  What
//! needs types of C++ stays in `cpp/src/w_wad.cc`.

#![allow(non_camel_case_types, non_snake_case)]

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, OsStr, c_char, c_int, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};

use edge_ddf::domain::DefKind;
use edge_lump::adapter::{GwaCacheAdapter, SingleLumpAdapter, WadArchiveAdapter};
use edge_lump::domain::{
    ArchiveKind, LumpData, LumpError, LumpId, LumpInfo, LumpKind, LumpList, LumpName,
};
use edge_lump::port::InboundArchivePort;
use edge_lump::service::{CachingLumpService, IndexedLumpService, LumpService};
use edge_parse::domain::SourceText;
use log::{debug, info, warn};

use crate::bridge::{self, I_Error};
use crate::c_text::{show, to_c};
use crate::game_files::{filekind_e, raw_filename_c};
use crate::node_builder::NodeBuilderAdapter;
use crate::path;
use crate::w_ddf::{self, DefinitionFile, DefinitionSources};
use crate::w_rts::{ScriptFile, ScriptSources};

/// `FLKIND_GWad` in cpp/src/w_wad.h.  The user cannot add these files.
const FLKIND_GWAD: c_int = 4;

// ---- Lumps in use by C++ ----

/// How many bytes of lumps stay in memory (see docs/lump-cache.md).  A level
/// needs 1 to 2.5 MB.
const CACHE_LIMIT: usize = 16 << 20;

/// The lumps which C++ uses at the moment.  C++ counts the users by itself,
/// with `W_CacheLumpNum` and `W_DoneWithLump`.
///
/// C++ uses the same memory as the cache, not a copy.  See [`LumpData`] for what
/// it needs.
#[derive(Default)]
pub struct LumpsInUse(BTreeMap<usize, CLump>);

struct CLump {
    data: LumpData,
    /// number of users.
    users: usize,
}

impl LumpsInUse {
    /// Adds a user of a lump, and returns the address of its data.
    pub fn add_user(&mut self, data: LumpData) -> *const u8 {
        let start = data.as_ptr();
        let lump = self
            .0
            .entry(start.addr())
            .or_insert(CLump { data, users: 0 });
        lump.users += 1;
        start
    }

    /// Removes a user.  After the last one, the cache may free the data.
    /// Returns false if no lump has this address.
    pub fn remove_user(&mut self, address: *const u8) -> bool {
        let Some(lump) = self.0.get_mut(&address.addr()) else {
            return false;
        };
        lump.users -= 1;
        if lump.users == 0 {
            self.0.remove(&address.addr());
        }
        true
    }

    /// The lump at this address, and the number of its users.
    pub fn get(&self, address: *const u8) -> Option<(&LumpData, usize)> {
        self.0
            .get(&address.addr())
            .map(|lump| (&lump.data, lump.users))
    }
}

/// Makes a lump name from the text C++ gives.  Returns `None` if it is too
/// long.
///
/// Nine letters are accepted, and the last one is ignored, as in the original
/// (see docs/observed-bugs.md).
pub fn lump_name(name: &[u8]) -> Option<LumpName> {
    if name.len() > 9 {
        return None;
    }
    let mut raw = [0; 8];
    let len = name.len().min(8);
    raw[..len].copy_from_slice(&name[..len]);
    Some(LumpName::from_raw(raw))
}

// ---- The files of the game ----

/// Finds all lumps, and keeps those which were read.
type Lumps = CachingLumpService<IndexedLumpService>;

static WADFILES: Mutex<Vec<raw_filename_c>> = Mutex::new(Vec::new());
static GAME: OnceLock<GameFiles> = OnceLock::new();
static IN_USE: OnceLock<Mutex<LumpsInUse>> = OnceLock::new();

struct GameFiles {
    lumps: Lumps,
    files: Vec<GameFile>,
    /// The position in `files` for each archive.
    file_of_archive: Vec<usize>,
    /// The names of all lumps, for C++.
    names: Vec<CString>,
}

/// An archive, or an RTS script.
struct GameFile {
    path: CString,
    /// type of file (FLKIND_XXX)
    kind: c_int,
    archive: Option<usize>,
}

/// Adds a WAD or other data file to the list of files to load.
pub fn W_AddRawFilename(file: &[u8], kind: filekind_e) {
    debug!("Added filename: {}", show(file));
    wadfiles().push(raw_filename_c {
        filename: file.to_vec(),
        kind,
    });
}

fn wadfiles() -> MutexGuard<'static, Vec<raw_filename_c>> {
    WADFILES.lock().expect("a panic ends the program")
}

/// Opens the files of `W_AddRawFilename`.
///
/// Files with a .wad extension are idlink files with multiple lumps.
/// Other files are single lumps with the base filename for the lump name.
/// Lump names can appear multiple times.
/// The name searcher looks backwards, so a later file
///   does override all earlier ones.
pub fn W_InitMultipleFiles(cache_dir: &[u8]) {
    let wadfiles = std::mem::take(&mut *wadfiles());

    // open all the files, load headers, and count lumps
    let archives = wadfiles.iter().filter_map(open_archive).collect();
    let cache_dir = Path::new(OsStr::from_bytes(cache_dir)).to_owned();
    let gl_nodes = GwaCacheAdapter::new(cache_dir, Box::new(NodeBuilderAdapter));
    let lumps = IndexedLumpService::new(archives, &gl_nodes)
        .unwrap_or_else(|error| I_Error(&format!("{error}\n")));

    if lumps.lumps().is_empty() {
        I_Error("W_InitMultipleFiles: no files found!\n");
    }

    let (files, file_of_archive) = number_files(&wadfiles, &lumps);
    let names = lumps
        .lumps()
        .iter()
        .map(|lump| to_c(lump.name.as_bytes()))
        .collect();
    if GAME
        .set(GameFiles {
            lumps: CachingLumpService::new(lumps, CACHE_LIMIT),
            files,
            file_of_archive,
            names,
        })
        .is_err()
    {
        I_Error("W_InitMultipleFiles: called twice\n");
    }
}

/// Returns `None` for RTS scripts, which are read by `W_ReadRTS`.
fn open_archive(file: &raw_filename_c) -> Option<(ArchiveKind, Box<dyn InboundArchivePort>)> {
    let path = Path::new(OsStr::from_bytes(&file.filename));
    let single = |name: &[u8]| {
        let name = lump_name(name).expect("the length was checked");
        SingleLumpAdapter::open(path, name).map(|a| Box::new(a) as Box<dyn InboundArchivePort>)
    };
    let (kind, archive) = match file.kind {
        filekind_e::FLKIND_RTS => return None,
        filekind_e::FLKIND_IWad => (ArchiveKind::Main, open_wad(path)),
        filekind_e::FLKIND_PWad | filekind_e::FLKIND_EWad | filekind_e::FLKIND_DWad => {
            (ArchiveKind::AddOn, open_wad(path))
        }
        filekind_e::FLKIND_DDF => (
            ArchiveKind::SingleLump,
            single(ddf_lump_name(path).as_bytes()),
        ),
        filekind_e::FLKIND_Lump => {
            let base = path::PATH_GetBasename(&file.filename);
            if base.len() > 8 {
                I_Error(&format!("Filename base of {} >8 chars", path.display()));
            }
            (ArchiveKind::SingleLump, single(base))
        }
    };
    match archive {
        Ok(archive) => Some((kind, archive)),
        Err(LumpError::NotAWad) => I_Error(&format!(
            "Wad file {} doesn't have IWAD or PWAD id\n",
            path.display()
        )),
        Err(error) => I_Error(&format!("Couldn't open file {}: {error}\n", path.display())),
    }
}

/// The name of the lump for a DDF file, such as `DDFTHING`
/// (`DDF_GetLumpNameForFile`).
fn ddf_lump_name(path: &Path) -> &'static str {
    let Ok(text) = std::fs::read(path) else {
        I_Error(&format!("Couldn't open DDF file: {}\n", path.display()))
    };
    match DefKind::detect(&text) {
        Ok(kind) => kind.lump_name(),
        Err(error) => I_Error(&format!("{error}: {}\n", path.display())),
    }
}

fn open_wad(path: &Path) -> Result<Box<dyn InboundArchivePort>, LumpError> {
    Ok(Box::new(WadArchiveAdapter::open(path)?))
}

/// Gives every file the number which it has in C++: the archives in their
/// order, each GWA file after its WAD, and the RTS scripts between them.
fn number_files(
    wadfiles: &[raw_filename_c],
    lumps: &dyn LumpService,
) -> (Vec<GameFile>, Vec<usize>) {
    let mut files = Vec::new();
    let mut file_of_archive = Vec::new();
    for file in wadfiles {
        let is_script = file.kind == filekind_e::FLKIND_RTS;
        let archive = (!is_script).then_some(file_of_archive.len());
        if !is_script {
            file_of_archive.push(files.len());
        }
        files.push(GameFile {
            path: to_c(&file.filename),
            kind: file.kind as c_int,
            archive,
        });

        let next = file_of_archive.len();
        if !is_script
            && next < lumps.archive_count()
            && lumps.archive_kind(next) == ArchiveKind::GlNodes
        {
            file_of_archive.push(files.len());
            files.push(GameFile {
                path: to_c(lumps.archive_path(next).as_os_str().as_bytes()),
                kind: FLKIND_GWAD,
                archive: Some(next),
            });
        }
    }
    (files, file_of_archive)
}

impl GameFile {
    /// EDGE.WAD had the definitions before EDGEDS.WAD existed
    fn is_standard(&self) -> bool {
        [filekind_e::FLKIND_EWad, filekind_e::FLKIND_DWad]
            .iter()
            .any(|&kind| kind as c_int == self.kind)
    }
}

impl GameFiles {
    fn lump(&self, lump: c_int) -> Option<&LumpInfo> {
        self.lumps.lumps().get(usize::try_from(lump).ok()?)
    }

    /// Ends the program if there is no such file.
    fn file(&self, file: c_int) -> &GameFile {
        usize::try_from(file)
            .ok()
            .and_then(|file| self.files.get(file))
            .unwrap_or_else(|| I_Error(&format!("No file with number {file}\n")))
    }

    /// For the definitions, which the game cannot start without.
    fn read(&self, id: LumpId) -> LumpData {
        self.lumps.read(id).unwrap_or_else(|error| {
            I_Error(&format!("W_ReadLump: cannot read lump {}: {error}", id.0))
        })
    }

    /// Finds a lump with DDF, RTS or COAL, or `ANIMATED` or `SWITCHES`.
    fn definition(&self, archive: usize, name: &[u8]) -> Option<LumpId> {
        let name = lump_name(name)?;
        let is_found = |lump: &LumpInfo| {
            lump.archive == archive && lump.kind == LumpKind::Definition && lump.name == name
        };
        self.lumps.lumps().iter().rposition(is_found).map(LumpId)
    }

    fn list(&self, file: c_int, list: c_int) -> &[LumpId] {
        // same order as lumplist_e in cpp/src/w_wad.h
        let list = match list {
            0 => LumpList::Sprites,
            1 => LumpList::Flats,
            2 => LumpList::Patches,
            3 => LumpList::Colourmaps,
            4 => LumpList::Textures,
            5 => LumpList::HighResolution,
            _ => I_Error(&format!("W_GetListLumps: bad `which' ({list})\n")),
        };
        self.file(file)
            .archive
            .map_or(&[], |archive| self.lumps.list(archive, list))
    }
}

/// Ends the program when the files are not open yet.
fn game() -> &'static GameFiles {
    GAME.get()
        .unwrap_or_else(|| I_Error("The WAD files are not open yet\n"))
}

fn number(id: Option<LumpId>) -> c_int {
    id.map_or(-1, |id| id.0 as c_int)
}

/// Finds a lump with one of the functions of [`LumpService`].
///
/// # Safety
/// `name` must be a C string.
unsafe fn find(name: *const c_char, find: fn(&Lumps, LumpName) -> Option<LumpId>) -> c_int {
    let name = unsafe { CStr::from_ptr(name) }.to_bytes();
    let Some(lump) = lump_name(name) else {
        warn!(
            "W_CheckNumForName: Name '{}' longer than 8 chars!",
            show(name)
        );
        return -1;
    };
    number(find(&game().lumps, lump))
}

// ---- Interface for the Rust code ----

/// Everything which `W_ReadRTS` reads.  `external` is the directory of the option
/// `-ddf`.
pub fn script_sources(external: Option<&[u8]>) -> ScriptSources {
    let game = game();
    let files = game.files.iter().filter_map(|file| {
        // all script files get parsed here
        if file.kind == filekind_e::FLKIND_RTS as c_int {
            return Some(ScriptFile::Rts(to_path(file.path.to_bytes())));
        }
        let id = game.definition(file.archive?, b"RSCRIPT")?;
        Some(ScriptFile::Lump {
            path: show(file.path.to_bytes()),
            is_standard: file.is_standard(),
            text: game.read(id),
        })
    });
    ScriptSources {
        files: files.collect(),
        external: external.map(to_path),
    }
}

fn to_path(name: &[u8]) -> PathBuf {
    Path::new(OsStr::from_bytes(name)).to_owned()
}

/// Everything which `W_ReadDDF` reads.  `external` is the directory of the option
/// `-ddf`.
pub fn definition_sources(external: Option<&[u8]>) -> DefinitionSources {
    let game = game();
    let ddf_names = DefKind::ALL.iter().map(|kind| kind.lump_name());
    let names: Vec<&str> = ddf_names.chain(["ANIMATED", "SWITCHES"]).collect();

    let mut files = Vec::new();
    for file in &game.files {
        let Some(archive) = file.archive else {
            continue; // an RTS script
        };
        let lumps = names.iter().filter_map(|&name| {
            let id = game.definition(archive, name.as_bytes())?;
            Some((name.to_owned(), game.read(id)))
        });
        let colourmaps = game
            .lumps
            .list(archive, LumpList::Colourmaps)
            .iter()
            .map(|id| {
                let lump = &game.lumps.lumps()[id.0];
                (SourceText::decode(lump.name.as_bytes()), lump.size)
            });
        files.push(DefinitionFile {
            path: show(file.path.to_bytes()),
            is_standard: file.is_standard(),
            lumps: lumps.collect(),
            colourmaps: colourmaps.collect(),
        });
    }

    let iwad = game
        .files
        .iter()
        .find(|file| file.kind == filekind_e::FLKIND_IWad as c_int);
    let extra_language = iwad.and_then(|file| {
        let name = w_ddf::extra_language_lump(file.path.to_bytes())?;
        let id = game.lumps.find(lump_name(name.as_bytes())?)?;
        Some((name.to_owned(), game.read(id)))
    });
    let external = external.map(to_path);
    DefinitionSources {
        files,
        external,
        extra_language,
    }
}

// ---- Interface for the C++ code (declared in cpp/src/w_wad.h) ----

// SAFETY, for all functions below: names are C strings, and other pointers
// are valid for the whole call.

/// Returns -1 if name not found.
///
/// -ACB- 1999/09/18 Added name to error message
#[unsafe(no_mangle)]
pub unsafe extern "C" fn W_CheckNumForName2(name: *const c_char) -> c_int {
    unsafe { find(name, LumpService::find) }
}

/// this looks for a graphic lump, skipping anything which would
/// not be suitable (especially flats and HIRES replacements).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn W_CheckNumForName_GFX(name: *const c_char) -> c_int {
    unsafe { find(name, LumpService::find_graphic) }
}

/// Returns -1 if name not found.
///
/// See [`LumpService::find_patch`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn W_CheckNumForTexPatch(name: *const c_char) -> c_int {
    unsafe { find(name, LumpService::find_patch) }
}

/// Calls W_CheckNumForName, but bombs out if not found.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn W_GetNumForName2(name: *const c_char) -> c_int {
    let lump = unsafe { W_CheckNumForName2(name) };
    if lump == -1 {
        let name = unsafe { CStr::from_ptr(name) }.to_bytes();
        I_Error(&format!(
            "W_GetNumForName: '{}' not found!",
            show(&name[..name.len().min(8)])
        ));
    }
    lump
}

/// Verifies that the given lump number is valid and has the given
/// name.
///
/// -AJA- 1999/11/26: written.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn W_VerifyLumpName(lump: c_int, name: *const c_char) -> bool {
    let name = unsafe { CStr::from_ptr(name) }.to_bytes();
    let name = &name[..name.len().min(8)];
    game()
        .lump(lump)
        .is_some_and(|lump| lump.name.as_bytes() == name)
}

/// Returns the buffer size needed to load the given lump.
#[unsafe(no_mangle)]
pub extern "C" fn W_LumpLength(lump: c_int) -> c_int {
    match game().lump(lump) {
        Some(info) => info.size as c_int,
        None => I_Error(&format!("W_LumpLength: {lump} >= numlumps")),
    }
}

/// The name stays valid until the program ends.
#[unsafe(no_mangle)]
pub extern "C" fn W_GetLumpName(lump: c_int) -> *const c_char {
    match usize::try_from(lump)
        .ok()
        .and_then(|lump| game().names.get(lump))
    {
        Some(name) => name.as_ptr(),
        None => I_Error(&format!("W_GetLumpName: {lump} >= numlumps")),
    }
}

/// Loads a lump, unless it is in the cache.  The data is valid until
/// `W_DoneWithLump`, which must be called once for each call of this function.
#[unsafe(no_mangle)]
pub extern "C" fn W_CacheLumpNum2(lump: c_int) -> *const c_void {
    // also checks the number
    let length = W_LumpLength(lump);
    let id = LumpId(lump as usize);
    let lumps = &game().lumps;
    if !lumps.is_cached(id) {
        // -KM- 1998/07/31 This puts the loading icon in the corner of the screen :-)
        bridge::bridge_show_disk_icon();
    }
    match lumps.read(id) {
        Ok(data) => in_use().add_user(data).cast(),
        Err(error) => I_Error(&format!(
            "W_ReadLump: cannot read {length} bytes of lump {lump}: {error}"
        )),
    }
}

/// # Safety
/// `name` must be a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn W_CacheLumpName2(name: *const c_char) -> *const c_void {
    W_CacheLumpNum2(unsafe { W_GetNumForName2(name) })
}

/// The cache may free the lump at any time after the last user is done, so
/// using the data after this is a mistake.
#[unsafe(no_mangle)]
pub extern "C" fn W_DoneWithLump(ptr: *const c_void) {
    let is_known = in_use().remove_user(ptr.cast());
    if !is_known {
        I_Error("W_DoneWithLump: not a lump, or it has no users!");
    }
}

fn in_use() -> MutexGuard<'static, LumpsInUse> {
    IN_USE
        .get_or_init(Mutex::default)
        .lock()
        .expect("a panic ends the program")
}

/// See [`LumpService::palette_for`].  Returns -1 for the global palette.
#[unsafe(no_mangle)]
pub extern "C" fn W_GetPaletteForLump(lump: c_int) -> c_int {
    if game().lump(lump).is_none() {
        I_Error(&format!("W_GetPaletteForLump: {lump} >= numlumps"));
    }
    number(game().lumps.palette_for(LumpId(lump as usize)))
}

/// Returns the file number containing the sequence, or -1 if not
/// found.  Search is from newest wad file to oldest wad file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn W_FindFlatSequence(
    start: *const c_char,
    end: *const c_char,
    s_offset: *mut c_int,
    e_offset: *mut c_int,
) -> c_int {
    let (start, end) = unsafe { (CStr::from_ptr(start), CStr::from_ptr(end)) };
    let (Some(start), Some(end)) = (lump_name(start.to_bytes()), lump_name(end.to_bytes())) else {
        return -1;
    };
    let game = game();
    let Some(flats) = game.lumps.find_flat_sequence(start, end) else {
        return -1;
    };
    let archive = game.lumps.lumps()[flats[0].0].archive;
    let first = game
        .lumps
        .list(archive, LumpList::Flats)
        .iter()
        .position(|&id| id == flats[0])
        .expect("the sequence is a part of this list");
    unsafe {
        *s_offset = first as c_int;
        *e_offset = (first + flats.len() - 1) as c_int;
    }
    game.file_of_archive[archive] as c_int
}

/// Same layout as in cpp/src/w_wad.h.
#[repr(C)]
pub struct wadtex_resource_c {
    // lump numbers, or -1 if nonexistent
    palette: c_int,
    pnames: c_int,
    texture1: c_int,
    texture2: c_int,
}

/// See [`LumpService::texture_lumps`].
#[unsafe(no_mangle)]
pub extern "C" fn W_GetTextureLumps(file: c_int, res: &mut wadtex_resource_c) {
    let game = game();
    let lumps = game
        .file(file)
        .archive
        .map(|archive| game.lumps.texture_lumps(archive));
    let lumps = lumps.unwrap_or_default();
    res.palette = number(lumps.palette);
    res.pnames = number(lumps.pnames);
    res.texture1 = number(lumps.texture1);
    res.texture2 = number(lumps.texture2);
}

#[unsafe(no_mangle)]
pub extern "C" fn W_GetNumFiles() -> c_int {
    game().files.len() as c_int
}

/// Returns one of the FLKIND_XXX values.
#[unsafe(no_mangle)]
pub extern "C" fn wad_file_kind(file: c_int) -> c_int {
    game().file(file).kind
}

#[unsafe(no_mangle)]
pub extern "C" fn wad_file_path(file: c_int) -> *const c_char {
    game().file(file).path.as_ptr()
}

/// Finds a lump with DDF, RTS or COAL, or `ANIMATED` or `SWITCHES`.  Returns -1
/// if the file has none.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wad_file_definition(file: c_int, name: *const c_char) -> c_int {
    let game = game();
    let Some(archive) = game.file(file).archive else {
        return -1;
    };
    number(game.definition(archive, unsafe { CStr::from_ptr(name) }.to_bytes()))
}

/// The size of a list.  `W_GetListLumps` uses this.
#[unsafe(no_mangle)]
pub extern "C" fn wad_list_size(file: c_int, which: c_int) -> c_int {
    game().list(file, which).len() as c_int
}

/// A lump in a list.  `W_GetListLumps` uses this.
#[unsafe(no_mangle)]
pub extern "C" fn wad_list_lump(file: c_int, which: c_int, index: c_int) -> c_int {
    let id = usize::try_from(index)
        .ok()
        .and_then(|i| game().list(file, which).get(i).copied());
    number(id)
}

/// `match` can be null.  A `for_file` below 1 shows the lumps of all files.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn W_ShowLumps(for_file: c_int, r#match: *const c_char) {
    let text = if r#match.is_null() {
        c""
    } else {
        unsafe { CStr::from_ptr(r#match) }
    };
    let text = show(text.to_bytes());
    info!("Lump list:");

    let game = game();
    let mut total = 0;
    for (i, lump) in game.lumps.lumps().iter().enumerate() {
        let file = game.file_of_archive[lump.archive] as c_int + 1;
        let name = show(lump.name.as_bytes());
        if (for_file >= 1 && file != for_file) || !name.contains(&text) {
            continue;
        }
        let kind = match lump.kind {
            LumpKind::Normal => "normal",
            LumpKind::Marker => "marker",
            LumpKind::TextureData => "wadtex",
            LumpKind::Definition => "ddf",
            LumpKind::Texture => "tx",
            LumpKind::Colourmap => "colmap",
            LumpKind::Flat => "flat",
            LumpKind::Sprite => "sprite",
            LumpKind::Patch => "patch",
            LumpKind::HighResolution => "hires",
        };
        info!(" {:4} {name:<9} {file:2} {kind:<6} {:7}", i + 1, lump.size);
        total += 1;
    }
    info!("Total: {total}");
}

#[unsafe(no_mangle)]
pub extern "C" fn W_ShowFiles() {
    const KINDS: [&str; 9] = [
        "iwad", "pwad", "edge", "defs", "gwa", "lump", "ddf", "demo", "rts",
    ];
    info!("File list:");
    for (i, file) in game().files.iter().enumerate() {
        let kind = KINDS[file.kind as usize];
        info!(" {:2} {kind:<4} \"{}\"", i + 1, show(file.path.to_bytes()));
    }
}
