//! Unit tests for `src/domain/sound_name.rs`.

use edge_core::domain::Sound;
use edge_parse::domain::{SourceProblem, read_sound_name};

fn read(text: &str) -> Result<Option<String>, String> {
    let fail = |message| {
        Err(SourceProblem { message, source: String::new(), line: 1, entry: None, line_text: None })
    };
    read_sound_name(text, &[Sound::new("PISTOL".to_owned())], &fail).map_err(|error| error.message)
}

#[test]
fn a_sound_must_exist() {
    assert_eq!(read("Pistol"), Ok(Some("Pistol".to_owned())));
    assert_eq!(read("NULL"), Ok(None));
    assert_eq!(read(""), Ok(None));
    assert_eq!(read("TOOLONGNAME"), Err("Unknown SFX: 'TOOLONGN'".to_owned()));
}
