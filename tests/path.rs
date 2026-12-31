//! Unit tests for `src/path.rs`.

use edge::path::{basename, dir, extension, join};

#[test]
fn splitting() {
    // path, dir, basename, extension
    for (path, d, b, e) in [
        ("doom.wad", "", "doom", "wad"),
        ("a/b/doom.wad", "a/b", "doom", "wad"),
        ("a\\doom.wad", "a", "doom", "wad"),
        ("/doom.wad", "", "/doom", "wad"),
        ("/a/doom.wad", "/a", "doom", "wad"),
        ("a.b/doom", "a.b", "doom", ""),
        (".edge", "", ".edge", ""),
        ("a/.edge", "a", ".edge", ""),
        ("x.tar.gz", "", "x.tar", "gz"),
        ("doom.", "", "doom", ""),
        ("a/", "a", "", ""),
        ("", "", "", ""),
    ] {
        let path = path.as_bytes();
        assert_eq!(dir(path), d.as_bytes(), "dir of {path:?}");
        assert_eq!(basename(path), b.as_bytes(), "basename of {path:?}");
        assert_eq!(extension(path), e.as_bytes(), "extension of {path:?}");
    }
}

#[test]
fn joining() {
    assert_eq!(join(b"a", b"b"), b"a/b");
    assert_eq!(join(b"a/", b"b"), b"a/b");
    assert_eq!(join(b"a\\", b"b"), b"a\\/b");
    assert_eq!(join(b"", b"b"), b"b");
    assert_eq!(join(b"a", b"/b"), b"/b");
}
