//! Unit tests for `src/adapter/directory_definition_adapter.rs`.

use edge_ddf::adapter::DirectoryDefinitionAdapter;
use edge_ddf::domain::{DefError, DefKind};
use edge_ddf::port::InboundDefinitionPort;

use crate::common::{TempDir, source};

#[test]
fn reads_the_file_of_a_kind() {
    let directory = TempDir::new("reads");
    std::fs::write(directory.0.join("things.ddf"), "<THINGS>").unwrap();
    let adapter = DirectoryDefinitionAdapter::new(directory.0.clone());
    let sources = adapter.sources(DefKind::Things).unwrap();
    assert_eq!(sources, [source("things.ddf", b"<THINGS>")]);
}

#[test]
fn a_missing_file_is_no_error() {
    let directory = TempDir::new("missing");
    let adapter = DirectoryDefinitionAdapter::new(directory.0.clone());
    assert_eq!(adapter.sources(DefKind::Things).unwrap(), []);
}

#[test]
fn an_unreadable_file_is_an_error() {
    let directory = TempDir::new("unreadable");
    std::fs::create_dir(directory.0.join("things.ddf")).unwrap();
    let adapter = DirectoryDefinitionAdapter::new(directory.0.clone());
    assert!(matches!(adapter.sources(DefKind::Things), Err(DefError::Io { .. })));
}
