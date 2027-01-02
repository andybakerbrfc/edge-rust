//! Unit tests for `src/w_rts.rs`.

use std::fs;
use std::path::{Path, PathBuf};

use edge::w_rts::{ScriptFile, ScriptSources, W_ReadRTS};
use edge_core::domain::{Definitions, RadScriptMap};
use edge_lump::domain::LumpData;
use edge_parse::domain::Strictness;
use edge_rts::domain::RadScriptError;

/// A script with one trigger of this tag, for its own map.
fn script(map: &str, tag: i32) -> String {
    format!("START_MAP {map}\nRADIUS_TRIGGER 0 0 1\nTAG {tag}\nEND_RADIUS_TRIGGER\nEND_MAP\n")
}

fn lump(is_standard: bool, text: &str) -> ScriptFile {
    ScriptFile::Lump {
        path: "test.wad".to_owned(),
        is_standard,
        text: LumpData::from(text.as_bytes()),
    }
}

/// An empty directory for one test.
fn directory(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).unwrap();
    path
}

fn read(
    files: Vec<ScriptFile>,
    external: Option<PathBuf>,
) -> Result<Vec<RadScriptMap>, RadScriptError> {
    let sources = ScriptSources { files, external };
    W_ReadRTS(sources, &Definitions::default(), Strictness::Strict)
}

/// The tag of each script.
fn tags(maps: &[RadScriptMap]) -> Vec<i32> {
    let scripts = maps.iter().flat_map(|map| &map.scripts);
    scripts.map(|script| script.tag).collect()
}

#[test]
fn files_and_lumps_are_read_in_their_order() {
    let path = directory("w_rts_order").join("user.rts");
    fs::write(&path, script("MAP01", 2)).unwrap();
    let files = vec![
        lump(true, &script("MAP01", 1)),
        ScriptFile::Rts(path),
        lump(false, &script("MAP02", 3)),
    ];
    // the file replaces the script of the first lump
    assert_eq!(tags(&read(files, None).unwrap()), [2, 3]);
}

#[test]
fn the_external_script_replaces_the_standard_one() {
    let external = directory("w_rts_external");
    fs::write(external.join("rscript.rts"), script("MAP05", 9)).unwrap();
    let files = vec![
        lump(true, &script("MAP01", 1)),
        lump(false, &script("MAP02", 2)),
    ];
    assert_eq!(tags(&read(files, Some(external)).unwrap()), [9, 2]);
}

#[test]
fn the_external_script_can_be_missing() {
    let external = directory("w_rts_empty");
    let files = vec![lump(true, &script("MAP01", 1))];
    assert_eq!(tags(&read(files, Some(external)).unwrap()), []);
}

#[test]
fn a_missing_file_is_an_error() {
    let path = directory("w_rts_missing").join("none.rts");
    let error = read(vec![ScriptFile::Rts(path)], None).unwrap_err();
    assert!(matches!(error, RadScriptError::Io { .. }));
}

#[test]
fn mistakes_name_the_lump() {
    let error = read(vec![lump(false, "END_MAP\n")], None).unwrap_err();
    assert!(error.to_string().contains("RSCRIPT LUMP"), "{error}");
}
