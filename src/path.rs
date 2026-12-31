//! File name handling (same rules as `cpp/epi/path.cc` on Linux).
//!
//! The standard library is not used for this because the rules differ: here
//! a backslash also separates directories, and names are never normalised.

#![allow(non_snake_case)]

/// On Windows the C++ code also accepts ':' (Kester added ':').
pub fn PATH_IsDirSep(c: u8) -> bool {
    c == b'/' || c == b'\\'
}

/// On Windows the C++ code checks for "Drive letter, colon and slash" and for
/// a "share name" (`\\server`) instead.
pub fn PATH_IsAbsolute(path: &[u8]) -> bool {
    path.first().is_some_and(|&c| PATH_IsDirSep(c))
}

/// Everything before the last separator.  Empty if there is no separator, or
/// if it is the first character.
pub fn PATH_GetDir(path: &[u8]) -> &[u8] {
    // back up until a slash or the start
    match path.iter().rposition(|&c| PATH_IsDirSep(c)) {
        Some(pos) => &path[..pos],
        None => b"",
    }
}

/// The part after the last dot, or empty.  Hidden files such as ".edge" have
/// no extension.
pub fn PATH_GetExtension(path: &[u8]) -> &[u8] {
    match extension_dot(path) {
        Some(dot) => &path[dot + 1..],
        None => b"",
    }
}

/// The file name without directory and extension.
pub fn PATH_GetBasename(path: &[u8]) -> &[u8] {
    // back up until a slash or the start
    // (a separator which is the first character counts as part of the name)
    let start = match path.iter().rposition(|&c| PATH_IsDirSep(c)) {
        None | Some(0) => 0,
        Some(pos) => pos + 1,
    };
    let end = extension_dot(path).unwrap_or(path.len());
    &path[start..end]
}

fn extension_dot(path: &[u8]) -> Option<usize> {
    // back up until a dot
    let pos = path.iter().rposition(|&c| c == b'.' || PATH_IsDirSep(c))?;
    // handle filenames that being with a dot
    // (un*x style hidden files)
    let hidden = pos == 0 || PATH_IsDirSep(path[pos - 1]);
    (path[pos] == b'.' && !hidden).then_some(pos)
}

/// Adds `name` to the directory `dir`, unless `name` is absolute.
pub fn PATH_Join(dir: &[u8], name: &[u8]) -> Vec<u8> {
    if PATH_IsAbsolute(name) {
        return name.to_vec();
    }
    let mut result = dir.to_vec();
    if result.last().is_some_and(|&c| c != b'/') {
        result.push(b'/');
    }
    result.extend_from_slice(name);
    result
}
