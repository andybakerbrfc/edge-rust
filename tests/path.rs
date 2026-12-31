//! Unit tests for `src/path.rs`.

use edge::path::{PATH_GetBasename, PATH_GetDir, PATH_GetExtension, PATH_Join};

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
        assert_eq!(PATH_GetDir(path), d.as_bytes(), "dir of {path:?}");
        assert_eq!(PATH_GetBasename(path), b.as_bytes(), "basename of {path:?}");
        assert_eq!(PATH_GetExtension(path), e.as_bytes(), "extension of {path:?}");
    }
}

#[test]
fn joining() {
    assert_eq!(PATH_Join(b"a", b"b"), b"a/b");
    assert_eq!(PATH_Join(b"a/", b"b"), b"a/b");
    assert_eq!(PATH_Join(b"a\\", b"b"), b"a\\/b");
    assert_eq!(PATH_Join(b"", b"b"), b"b");
    assert_eq!(PATH_Join(b"a", b"/b"), b"/b");
}
