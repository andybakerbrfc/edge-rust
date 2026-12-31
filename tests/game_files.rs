//! Unit tests for `src/game_files.rs`.

mod common;

use common::args;
use edge::c_text::show;
use edge::game_files::{AddCommandLineFiles, filekind_e, find_main_wads};

/// A temporary directory holding some empty files.
struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(name: &str, files: &[&str]) -> Self {
        let dir =
            std::env::temp_dir().join(format!("edge-files-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for file in files {
            std::fs::write(dir.join(file), "").unwrap();
        }
        Self(dir)
    }
    fn name(&self) -> &str {
        self.0.to_str().unwrap()
    }
    fn file(&self, name: &str) -> Vec<u8> {
        format!("{}/{name}", self.name()).into_bytes()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn files(list: &[&str]) -> Vec<(String, filekind_e)> {
    AddCommandLineFiles(&args(list), b"game")
        .unwrap()
        .iter()
        .map(|f| (show(&f.filename), f.kind))
        .collect()
}

#[test]
fn doom2_is_preferred() {
    let dir = TempDir::new("prefer", &["doom.wad", "doom2.wad", "edge.wad"]);
    let wads = find_main_wads(&args(&["-iwad", dir.name()]), b".", None).unwrap();
    assert_eq!(wads.iwad, dir.file("doom2.wad"));
    assert_eq!(wads.edge_wad, dir.file("edge.wad"));
}

#[test]
fn definitions_wad_is_found_in_either_directory() {
    let iwads = TempDir::new("ds-iwads", &["doom.wad", "edge.wad"]);
    let game = TempDir::new("ds-game", &[]);
    let find = || {
        find_main_wads(&args(&["-iwad", iwads.name()]), game.name().as_bytes(), None)
            .unwrap()
            .definitions_wad
    };
    assert_eq!(find(), None);

    std::fs::write(game.0.join("edgeds.wad"), "").unwrap();
    assert_eq!(find(), Some(game.file("edgeds.wad")));

    std::fs::write(iwads.0.join("edgeds.wad"), "").unwrap();
    assert_eq!(find(), Some(iwads.file("edgeds.wad")));
}

#[test]
fn iwad_name_gets_extension_and_directory() {
    let dir = TempDir::new("name", &["tnt.wad", "edge.wad"]);
    let env = Some(dir.name().as_bytes());
    let wads = find_main_wads(&args(&["-iwad", "tnt"]), b".", env).unwrap();
    assert_eq!(wads.iwad, dir.file("tnt.wad"));
}

#[test]
fn game_directory_is_searched_last() {
    let iwads = TempDir::new("iwads", &["tnt.wad"]);
    let game = TempDir::new("game", &["doom2.wad", "edge.wad"]);
    let env = Some(iwads.name().as_bytes());
    let wads = find_main_wads(&args(&[]), game.name().as_bytes(), env).unwrap();
    assert_eq!(wads.iwad, iwads.file("tnt.wad"));
    assert_eq!(wads.edge_wad, game.file("edge.wad"));
}

#[test]
fn missing_wads() {
    let empty = TempDir::new("empty", &[]);
    let dir = empty.name();
    let find = |list: &[&str]| find_main_wads(&args(list), dir.as_bytes(), None).unwrap_err();
    assert!(find(&["-iwad", dir]).contains("No IWADS found"));
    assert!(find(&["-iwad", "nope"]).contains("Unable to add specified 'nope.wad'"));

    let no_edge = TempDir::new("no-edge", &["doom.wad"]);
    let error = find_main_wads(
        &args(&["-iwad", no_edge.name()]),
        no_edge.name().as_bytes(),
        None,
    );
    assert!(error.unwrap_err().contains("required edge.wad"));
}

#[test]
fn kinds_and_loading_order() {
    assert_eq!(
        files(&[
            "loose.WAD", "-deh", "p.bex", "-file", "a.wad", "/abs/b.ddf", "-fast", "-script",
            "s.rts", "-FILE", "c.hwa", "lump",
        ]),
        [
            ("game/loose.WAD".to_owned(), filekind_e::FLKIND_PWad),
            ("game/a.wad".to_owned(), filekind_e::FLKIND_PWad),
            ("/abs/b.ddf".to_owned(), filekind_e::FLKIND_DDF),
            ("game/c.hwa".to_owned(), filekind_e::FLKIND_HWad),
            ("game/lump".to_owned(), filekind_e::FLKIND_Lump),
            ("game/s.rts".to_owned(), filekind_e::FLKIND_RTS),
            ("game/p.bex".to_owned(), filekind_e::FLKIND_Deh),
        ]
    );
}

#[test]
fn unsuitable_files_are_refused() {
    let error = |list: &[&str]| AddCommandLineFiles(&args(list), b".").unwrap_err();
    assert_eq!(
        error(&["-script", "a.wad"]),
        "Illegal filename for -script: a.wad\n"
    );
    assert_eq!(error(&["-deh", "a.RTS"]), "Illegal filename for -deh: a.RTS\n");
    assert!(error(&["-file", "a.edm"]).contains("no longer supported"));
}
