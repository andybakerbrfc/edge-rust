//! Unit tests for `src/adapter/file_script_adapter.rs`.

use std::path::PathBuf;

use edge_rts::adapter::FileScriptAdapter;
use edge_rts::domain::RadScriptError;
use edge_rts::port::InboundScriptPort;

/// A directory which is deleted at the end of the test.
struct TempDir(PathBuf);

impl TempDir {
    /// Each test needs its own `name`.
    fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!("edge-rts-{}-{name}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_standard_script_comes_before_the_files() {
    let directory = TempDir::new("order");
    let file = directory.0.join("a.rts");
    std::fs::write(&file, "a").unwrap();
    std::fs::write(directory.0.join("rscript.rts"), "standard").unwrap();
    let adapter = FileScriptAdapter::new(Some(directory.0.clone()), vec![file.clone()]);
    let sources = adapter.sources().unwrap();
    let texts: Vec<&[u8]> = sources.iter().map(|source| source.text.as_slice()).collect();
    assert_eq!(texts, [&b"standard"[..], b"a"]);
    assert_eq!(sources[1].name, file.display().to_string());
}

#[test]
fn only_the_standard_script_may_be_missing() {
    let directory = TempDir::new("missing");
    let adapter = FileScriptAdapter::new(Some(directory.0.clone()), Vec::new());
    assert!(adapter.sources().unwrap().is_empty());
    let adapter = FileScriptAdapter::new(None, vec![directory.0.join("a.rts")]);
    assert!(matches!(adapter.sources(), Err(RadScriptError::Io { .. })));
}
