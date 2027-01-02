use crate::domain::{
    Animation, Attack, Colourmap, Font, Game, Image, LanguageStore, Level, LineType, PlaylistEntry,
    SectorType, Sound, State, Style, Switch, ThingType, Weapon,
};

/// All definitions of the game, in the order in which they were first defined.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Definitions {
    /// `language`
    ///
    /// -ACB- 2004/06/27 Implemented
    /// -ACB- 2004/07/28 Languages instance
    pub languages: LanguageStore,
    /// `colourmaps`
    ///
    /// -ACB- 2004/06/10 Implemented
    pub colourmaps: Vec<Colourmap>,
    /// `imagedefs`
    pub images: Vec<Image>,
    /// `fontdefs`
    ///
    /// -ACB- 2004/06/03 Replaced array and size with purpose-built class
    ///
    /// <-- Consistent with existing behaviour (-ACB- 2004/05/04)
    pub fonts: Vec<Font>,
    /// `styledefs`
    pub styles: Vec<Style>,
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
    /// `gamedefs`
    ///
    /// -ACB- 2004/06/21 Implemented
    ///
    /// <-- Consistent with existing behaviour (-ACB- 2004/05/23)
    pub games: Vec<Game>,
    /// `mapdefs`
    ///
    /// -ACB- 2004/06/29 Implemented
    ///
    /// The same name can occur several times, see number 13 in
    /// `docs/observed-bugs.md`.  The last one counts.
    pub levels: Vec<Level>,
    /// `states`: those of all attacks, things and weapons together.
    ///
    /// C++ also keeps the states of replaced definitions.  A redirector with a large
    /// number can reach them, so they stay in Rust too.
    pub states: Vec<State>,
    /// `atkdefs`
    ///
    /// -ACB- 2004/06/09 Implemented
    pub attacks: Vec<Attack>,
    /// `weapondefs`
    ///
    /// -ACB- 2004/07/14 Implemented
    pub weapons: Vec<Weapon>,
    /// `mobjtypes`.  A thing which is changed again becomes the last one.
    pub things: Vec<ThingType>,
    /// How many [`SharedList`](crate::domain::SharedList)s were created so far.
    pub shared_lists: usize,
    /// `linetypes`
    ///
    /// -ACB- 2004/07/05 Implemented
    pub lines: Vec<LineType>,
    /// `sectortypes`
    ///
    /// -ACB- 2004/07/05 Implemented
    pub sectors: Vec<SectorType>,
}
