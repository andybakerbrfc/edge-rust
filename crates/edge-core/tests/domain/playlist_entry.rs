//! Unit tests for `src/domain/playlist_entry.rs`.

use edge_core::domain::{MusicFormat, MusicSource, PlaylistEntry};

#[test]
fn a_new_entry_has_no_music() {
    let entry = PlaylistEntry::new(3);
    assert_eq!(entry.number, 3);
    assert_eq!((entry.format, entry.source), (MusicFormat::Unknown, MusicSource::Unknown));
}
