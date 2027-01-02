use edge_core::domain::Sound;

use crate::domain::{SourceProblem, same_name};

/// The name of a sound (`DDF_MainLookupSound` and `sfxdef_container_c::GetEffect`).
/// `None` if there is no such sound.  `tolerate` reports this.
pub fn read_sound_name(
    text: &str,
    sounds: &[Sound],
    tolerate: &dyn Fn(String) -> Result<(), SourceProblem>,
) -> Result<Option<String>, SourceProblem> {
    // -ACB- 1998/07/08 Checked the S_sfx table for sfx names.
    // -ACB- 1998/07/18 Removed to the need set *currentcmdlist[commandref].data to -1
    // -KM- 1998/09/27 Fixed this func because of sounds.ddf
    // -KM- 1998/10/29 sfx_t finished
    //
    // NULL Sound
    if text.is_empty() || same_name(text, "NULL") {
        return Ok(None);
    }
    if Sound::find_all(sounds, text).is_empty() {
        let start: String = text.chars().take(8).collect();
        tolerate(format!("Unknown SFX: '{start}'"))?;
        return Ok(None);
    }
    Ok(Some(text.to_owned()))
}
