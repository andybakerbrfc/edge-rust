use crate::domain::SoundId;

/// Sound Effect Definition (`sfxdef_c`)
///
/// -KM- 1998/09/27 Finished :-)
///
/// The C++ version also has a number, which is the position in the list.  Rust
/// does not need it:
///
/// -AJA- Changed to a sfx_t.  It serves two purposes: (a) hold the
///       sound ID, like before, (b) better memory usage, as we don't
///       need to allocate a new sfx_t for non-wildcard sounds.
#[derive(Clone, Debug, PartialEq)]
pub struct Sound {
    pub name: String,
    /// full sound lump name (or file name).  Not used if there is a file name.
    pub lump_name: String,
    /// Empty if the sound is in a lump.
    pub file_name: String,
    /// Sfx singularity (only one at a time), or 0 if not singular
    pub singularity: i32,
    /// priority (lower is more important)
    pub priority: i32,
    /// volume adjustment (1 is normal, lower is quieter)
    pub volume: f32,
    /// -KM- 1998/09/01  Looping: for non NULL origins
    pub looping: bool,
    /// -AJA- 2000/04/19: Prefer to play the whole sound rather than
    ///       chopping it off with a new sound.
    pub precious: bool,
    /// distance limit, if the hearer is further away than `max_distance`
    /// then the this sound won't be played at all.
    pub max_distance: f32,
}

impl Sound {
    /// `S_CLIPPING_DIST`
    pub const DEFAULT_MAX_DISTANCE: f32 = 4000.0;

    /// A sound with the default values (`sfxdef_c::Default`).
    pub fn new(name: String) -> Sound {
        Sound {
            name,
            lump_name: String::new(),
            file_name: String::new(),
            singularity: 0,
            priority: 999,
            volume: 1.0,
            looping: false,
            precious: false,
            max_distance: Sound::DEFAULT_MAX_DISTANCE,
        }
    }

    /// The positions of all sounds with this name, the last one first
    /// (`sfxdef_container_c::GetEffect`).  If there are several, the engine plays
    /// one of them at random.
    ///
    /// A `?` stands for any character, or for none at the end.  Only the first
    /// eight characters count, see number 12 in `docs/observed-bugs.md`.
    pub fn find_all(sounds: &[Sound], name: &str) -> Vec<usize> {
        // The result replaces `sfx_t`, and these comments about it:
        //
        // -KM- 1998/10/29
        // -ACB- 1999/11/06 Zero based array is not ANSI compliant
        // -AJA- I'm also relying on the [1] within sfxdef_c.
        // -AJA- optimisation to save some memory
        let found = |&i: &usize| matches_wildcards(name, &sounds[i].name);
        (0..sounds.len()).rev().filter(found).collect()
    }

    /// The sound to play for this name, or `None` if there is none (`LookupEffectDef`).
    ///
    /// Only the simulation and the user interface choose.  The sound code plays what it
    /// is told, because its choice could differ between the players of a network game.
    ///
    /// `m_random` is `M_Random`.  It is called only if there are several sounds, as in
    /// C++.  The caller does not choose at all if sound is off or during
    /// `fast_forward_active`, because C++ then takes no number either.
    pub fn choose(
        sounds: &[Sound],
        name: &str,
        m_random: impl FnOnce() -> u8,
    ) -> Option<SoundId> {
        let found = Sound::find_all(sounds, name);
        // need to use M_Random here to prevent demos and net games
        // getting out of sync.
        let index = if found.len() > 1 { usize::from(m_random()) % found.len() } else { 0 };
        found.get(index).copied().map(SoundId)
    }
}

/// `strncasecmpwild`, when it returns 0 for eight characters
fn matches_wildcards(a: &str, b: &str) -> bool {
    let (mut a, mut b) = (a.chars(), b.chars());
    for _ in 0..8 {
        match (a.next(), b.next()) {
            (Some(a), Some(b)) if a == '?' || b == '?' || a.eq_ignore_ascii_case(&b) => {}
            (None, None) | (Some('?'), None) | (None, Some('?')) => return true,
            _ => return false,
        }
    }
    // -KM- 1999/01/29 If strings are equal return equal.
    true
}
