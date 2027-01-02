//! Unit tests for `src/domain/node_build_error.rs`.

use edge_bsp_gen::domain::NodeBuildError;

#[test]
fn messages_name_the_level() {
    let (level, reason) = ("MAP01".to_owned(), "no good".to_owned());
    let error = NodeBuildError::BadLevel { level: level.clone(), reason: reason.clone() };
    assert_eq!(error.to_string(), "MAP01: no good");
    let error = NodeBuildError::Internal { level, reason };
    assert_eq!(error.to_string(), "INTERNAL ERROR: MAP01: no good");
}

#[test]
fn can_be_made_from_an_io_error() {
    let error = NodeBuildError::from(std::io::Error::other("disk on fire"));
    assert_eq!(error.to_string(), "disk on fire");
}
