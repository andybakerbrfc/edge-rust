use crate::domain::{Animation, PlaylistEntry, Sound, Switch};

/// All definitions of the game, in the order in which they were first defined.
///
/// The other kinds follow when they are ported.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Definitions {
    /// `sfxdefs`
    ///
    /// -ACB- 2004/07/25 Implemented
    pub sounds: Vec<Sound>,
    /// `animdefs`
    ///
    /// -ACB- 2004/06/03 Replaced array and size with purpose-built class
    /// -ACB- 2004/06/03 Implemented
    ///
    /// In Rust, a `Vec` is enough.  `DDF_AnimInit` cleared the list, which is
    /// not needed for new `Definitions`:
    ///
    /// <-- Consistent with existing behaviour (-ACB- 2004/05/04)
    pub animations: Vec<Animation>,
    /// `switchdefs`
    ///
    /// -ACB- 2004/06/04 Implemented
    pub switches: Vec<Switch>,
    /// `playlist`
    ///
    /// -ACB- 2004/06/04 Implemented
    /// -ACB- 2004/05/04 Use container
    /// -ACB- 2004/05/04 Cut our playlist down to size
    ///
    /// The last one was about `Trim`, which is not needed for a `Vec`.
    pub playlist: Vec<PlaylistEntry>,
}
