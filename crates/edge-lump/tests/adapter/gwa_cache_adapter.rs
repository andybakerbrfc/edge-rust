//! Unit tests for `src/adapter/gwa_cache_adapter.rs`.

use std::cell::RefCell;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use edge_lump::adapter::GwaCacheAdapter;
use edge_lump::domain::LumpError;
use edge_lump::port::{InboundGlNodesPort, OutboundNodeBuilderPort};

use crate::common::{TempDir, wad};

/// Writes a GWA file with one lump called BUILT.
#[derive(Clone, Default)]
struct FakeBuilder(Rc<RefCell<Vec<PathBuf>>>);

impl OutboundNodeBuilderPort for FakeBuilder {
    fn build(&self, _wad: &Path, gwa: &Path) -> Result<(), String> {
        self.0.borrow_mut().push(gwa.to_owned());
        std::fs::write(gwa, wad(&[("BUILT", b"x")])).map_err(|e| e.to_string())
    }
}

struct FailingBuilder;

impl OutboundNodeBuilderPort for FailingBuilder {
    fn build(&self, _wad: &Path, _gwa: &Path) -> Result<(), String> {
        Err("bad level".to_owned())
    }
}

struct Fixture {
    dir: TempDir,
    builder: FakeBuilder,
    nodes: GwaCacheAdapter,
}

impl Fixture {
    fn new(name: &str) -> Fixture {
        let dir = TempDir::new(name);
        std::fs::create_dir(dir.0.join("cache")).unwrap();
        let builder = FakeBuilder::default();
        let nodes = GwaCacheAdapter::new(dir.0.join("cache"), Box::new(builder.clone()));
        let fixture = Fixture { dir, builder, nodes };
        fixture.write("LEVEL.WAD", &wad(&[("MAP01", b"")]), 100);
        fixture
    }

    /// Writes a file which was changed `age` seconds ago.
    fn write(&self, name: &str, contents: &[u8], age: u64) {
        let path = self.dir.0.join(name);
        std::fs::write(&path, contents).unwrap();
        let time = SystemTime::now() - Duration::from_secs(age);
        File::options().write(true).open(path).unwrap().set_modified(time).unwrap();
    }

    /// Opens the nodes, and returns the name of their first lump.
    fn open(&self) -> String {
        let archive = self.nodes.open(&self.dir.0.join("LEVEL.WAD")).unwrap();
        String::from_utf8(archive.entries()[0].name_in_file().to_vec()).unwrap()
    }

    fn times_built(&self) -> usize {
        self.builder.0.borrow().len()
    }
}

#[test]
fn nodes_are_built_once() {
    let fixture = Fixture::new("gwa-once");
    assert_eq!(fixture.open(), "BUILT");
    assert_eq!(fixture.open(), "BUILT");
    assert_eq!(fixture.times_built(), 1);
}

#[test]
fn the_cached_file_is_named_after_the_wad_and_its_directory() {
    let fixture = Fixture::new("gwa-name");
    fixture.open();
    fixture.write("LEVEL.WAD", &wad(&[("MAP02", b"")]), 100);
    fixture.open();

    let built = fixture.builder.0.borrow();
    assert_eq!(built.len(), 2);
    assert_ne!(built[0], built[1]);
    for path in built.iter() {
        let name = path.file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with("LEVEL-") && name.ends_with(".gwa"), "{name}");
        assert_eq!(name.len(), "LEVEL-330C79-E2A9DB.gwa".len());
        assert_eq!(path.parent(), Some(&*fixture.dir.0.join("cache")));
    }
}

#[test]
fn an_outdated_file_is_built_again() {
    let fixture = Fixture::new("gwa-old");
    fixture.open();
    let cached = fixture.builder.0.borrow()[0].clone();
    fixture.write(cached.to_str().unwrap(), &wad(&[("OLD", b"x")]), 200);
    assert_eq!(fixture.open(), "BUILT");
    assert_eq!(fixture.times_built(), 2);
}

#[test]
fn a_file_beside_the_wad_is_preferred() {
    let fixture = Fixture::new("gwa-local");
    fixture.open();
    fixture.write("LEVEL.gwa", &wad(&[("LOCAL", b"x")]), 50);
    assert_eq!(fixture.open(), "LOCAL");
    // unless it is older than the WAD
    fixture.write("LEVEL.gwa", &wad(&[("LOCAL", b"x")]), 200);
    assert_eq!(fixture.open(), "BUILT");
}

#[test]
fn a_failure_of_the_builder_is_reported() {
    let fixture = Fixture::new("gwa-fail");
    let nodes = GwaCacheAdapter::new(fixture.dir.0.join("cache"), Box::new(FailingBuilder));
    let result = nodes.open(&fixture.dir.0.join("LEVEL.WAD"));
    assert!(matches!(result, Err(LumpError::NodesNotBuilt(reason)) if reason == "bad level"));
}
