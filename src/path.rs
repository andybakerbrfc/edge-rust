//! File name handling (same rules as `cpp/epi/path.cc` on Linux).
//!
//! The standard library is not used for this because the rules differ: here
//! a backslash also separates directories, and names are never normalised.

pub fn is_separator(c: u8) -> bool {
    c == b'/' || c == b'\\'
}

pub fn is_absolute(path: &[u8]) -> bool {
    path.first().is_some_and(|&c| is_separator(c))
}

/// Everything before the last separator.  Empty if there is no separator, or
/// if it is the first character.
pub fn dir(path: &[u8]) -> &[u8] {
    match path.iter().rposition(|&c| is_separator(c)) {
        Some(pos) => &path[..pos],
        None => b"",
    }
}

/// The part after the last dot, or empty.  Hidden files such as ".edge" have
/// no extension.
pub fn extension(path: &[u8]) -> &[u8] {
    match extension_dot(path) {
        Some(dot) => &path[dot + 1..],
        None => b"",
    }
}

/// The file name without directory and extension.
pub fn basename(path: &[u8]) -> &[u8] {
    // a separator which is the first character counts as part of the name
    let start = match path.iter().rposition(|&c| is_separator(c)) {
        None | Some(0) => 0,
        Some(pos) => pos + 1,
    };
    let end = extension_dot(path).unwrap_or(path.len());
    &path[start..end]
}

fn extension_dot(path: &[u8]) -> Option<usize> {
    let pos = path.iter().rposition(|&c| c == b'.' || is_separator(c))?;
    let hidden = pos == 0 || is_separator(path[pos - 1]);
    (path[pos] == b'.' && !hidden).then_some(pos)
}

/// Adds `name` to the directory `dir`, unless `name` is absolute.
pub fn join(dir: &[u8], name: &[u8]) -> Vec<u8> {
    if is_absolute(name) {
        return name.to_vec();
    }
    let mut result = dir.to_vec();
    if result.last().is_some_and(|&c| c != b'/') {
        result.push(b'/');
    }
    result.extend_from_slice(name);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
