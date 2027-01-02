//! Unit tests for `src/domain/def_kind.rs`.

use std::collections::HashSet;

use edge_ddf::domain::{DefError, DefKind};

#[test]
fn each_kind_is_read_once() {
    let kinds: HashSet<DefKind> = DefKind::ALL.into();
    assert_eq!(kinds.len(), 16);
}

#[test]
fn a_file_is_detected_by_its_marker() {
    for kind in DefKind::ALL {
        let text = format!("\r\n <{}>\n[X]", kind.marker().to_lowercase());
        assert_eq!(DefKind::detect(text.as_bytes()).unwrap(), kind);
    }
}

#[test]
fn comments_and_directives_before_the_marker_are_skipped() {
    let text = b"// <LINES>\n#VERSION 1.31 <LINES>\n<THINGS>";
    assert_eq!(DefKind::detect(text).unwrap(), DefKind::Things);
}

#[test]
fn an_unknown_marker_is_an_error() {
    let error = DefKind::detect(b"<MONSTERS>").unwrap_err();
    assert!(matches!(error, DefError::UnknownMarker(marker) if marker == "MONSTERS"));
}

#[test]
fn a_missing_marker_is_an_error() {
    for text in [&b""[..], b"[IMP]\n<THINGS>", b"<>", b"// <THINGS>"] {
        assert!(matches!(DefKind::detect(text), Err(DefError::MissingMarker)));
    }
}
