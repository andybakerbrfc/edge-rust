//! Unit tests for `src/service/playlist_target.rs`.

use edge_core::domain::{Definitions, MusicFormat, MusicSource, PlaylistEntry};
use edge_ddf::domain::DefKind;
use edge_parse::domain::Strictness;

use crate::common::{apply, apply_error};

fn playlist(text: &str) -> Vec<PlaylistEntry> {
    let mut definitions = Definitions::default();
    apply(DefKind::Playlists, text, Strictness::Strict, &mut definitions).unwrap();
    definitions.playlist
}

fn error(text: &str) -> String {
    apply_error(DefKind::Playlists, text)
}

#[test]
fn music_info_has_three_parts() {
    let list = playlist("[07] MUSICINFO=OGG:FILE:\"a:b.ogg\";");
    assert_eq!(list, [PlaylistEntry {
        number: 7,
        format: MusicFormat::Ogg,
        source: MusicSource::File,
        info: "a:b.ogg".to_owned(),
    }]);
}

#[test]
fn entries_with_the_same_number_are_the_same() {
    let list = playlist("[7] MUSICINFO=MUS:LUMP:A; [07] MUSICINFO=MUS:LUMP:B;");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].info, "B");
}

#[test]
fn numbers_start_at_1() {
    assert_eq!(error("[0]"), "Bad music number in playlist.ddf: 0");
    assert_eq!(error("[X]"), "Bad music number in playlist.ddf: X");
}

#[test]
fn wrong_music_info_is_an_error() {
    let long = "X".repeat(255);
    for (info, message) in [
        ("MUS", "Premature end of music info"),
        ("MUS:LUMP", "Premature end of music info"),
        ("WAV:LUMP:A", "Unknown music type: 'WAV'"),
        ("MUS:DISC:A", "Unknown music info: 'DISC'"),
        (long.as_str(), "Music info too big"),
    ] {
        let expected = format!("DDF_MusicParseInfo: {message}");
        assert_eq!(error(&format!("[1] MUSICINFO={info};")), expected);
    }
}
