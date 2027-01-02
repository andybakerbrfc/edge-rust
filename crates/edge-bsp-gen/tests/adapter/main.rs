mod gwa_file_adapter;
mod system_clock_adapter;
mod wad_file_adapter;

/// A file name which no other test uses.
fn temporary_file(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name)
}
