//! Finds the lumps which mark the start of a level.

use log::{debug, warn};

use crate::domain::{ArchiveEntry, LumpName};

const LEVEL_LUMPS: [&[u8]; 4] = [b"THINGS", b"LINEDEFS", b"SIDEDEFS", b"VERTEXES"];
const GL_LUMPS: [&[u8]; 4] = [b"GL_VERT", b"GL_SEGS", b"GL_SSECT", b"GL_NODES"];

/// Returns the positions of the level markers (MAP03, E1M7, etc) in an
/// archive.  `names` are the final names of its lumps.
///
/// Because EDGE supports arbitrary names (via DDF), we look at the
/// sequence of lumps _after_ this one, which works well since their
/// order is fixed (e.g. THINGS is always first).
pub(super) fn find_level_markers(entries: &[ArchiveEntry], names: &[LumpName]) -> Vec<usize> {
    let mut markers: Vec<usize> = Vec::new();

    for (i, name) in names.iter().enumerate() {
        // we only test four lumps (it is enough), but fewer definitely
        // means this is not a level marker.
        let Some(following) = entries.get(i + 1..i + 5) else {
            break;
        };
        let is_followed_by = |lumps: [&[u8]; 4]| {
            // these must be in upper case in the file
            following.iter().zip(lumps).all(|(entry, lump)| entry.name_in_file() == lump)
        };

        if is_followed_by(LEVEL_LUMPS) {
            if name.as_bytes().len() > 5 {
                warn!("Level name '{name}' is too long !!");
                continue;
            }

            // check for duplicates (Slige sometimes does this)
            if markers.iter().any(|&marker| names[marker] == *name) {
                warn!("Duplicate level '{name}' ignored.");
                continue;
            }
            markers.push(i);
        } else if is_followed_by(GL_LUMPS) {
            // handle GL nodes here too
            markers.push(i);
        }
    }
    markers
}

/// Determine if WAD file contains GL nodes for every level.
///
/// The nodes of MAP01 have the marker GL_MAP01, which comes after it.
pub(super) fn has_internal_gl_nodes(markers: &[usize], names: &[LumpName]) -> bool {
    let is_gl = |marker: usize| names[marker].as_bytes().starts_with(b"GL_");

    let mut levels = 0;
    let mut glnodes = 0;
    for (i, &level) in markers.iter().enumerate() {
        if is_gl(level) {
            continue;
        }
        levels += 1;

        let gl_marker = [b"GL_", names[level].as_bytes()].concat();
        if markers[i + 1..].iter().any(|&other| names[other].as_bytes() == gl_marker) {
            glnodes += 1;
        }
    }
    debug!("Levels {levels}, Internal GL nodes {glnodes}");

    levels == glnodes
}
