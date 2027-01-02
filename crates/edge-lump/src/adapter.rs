//! Archives on disk.

mod gwa_cache_adapter;
mod single_lump_adapter;
mod wad_archive_adapter;

pub use gwa_cache_adapter::GwaCacheAdapter;
pub use single_lump_adapter::SingleLumpAdapter;
pub use wad_archive_adapter::WadArchiveAdapter;
