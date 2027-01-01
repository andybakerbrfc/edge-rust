//! Unit tests for `src/adapter/gwa_file_adapter.rs`.

use edge_bsp_gen::adapter::GwaFileAdapter;
use edge_bsp_gen::port::OutboundGwaPort;

#[test]
fn replaces_the_file() {
    let path = crate::temporary_file("replaced.gwa");
    std::fs::write(&path, b"something longer").unwrap();
    let gwa = GwaFileAdapter::new(&path);
    gwa.write(b"PWAD").unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), b"PWAD");
    assert_eq!(gwa.name(), path.display().to_string());
}

#[test]
fn reports_a_directory_that_does_not_exist() {
    let path = crate::temporary_file("no-such-directory").join("test.gwa");
    assert!(GwaFileAdapter::new(&path).write(b"PWAD").is_err());
}
