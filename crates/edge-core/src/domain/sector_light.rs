/// --> Light information class (`lightdef_c`)
#[derive(Clone, Debug, PartialEq)]
pub struct SectorLight {
    pub kind: LightKind,
    /// light level to change to (for SET and FADE)
    pub level: i32,
    /// chance value for FLASH type
    pub chance: f32,
    // time remaining dark and bright, in tics
    pub dark_time: i32,
    pub bright_time: i32,
    /// synchronisation time, in tics
    pub sync: i32,
    /// stepping used for FADE and GLOW types
    pub step: i32,
}

/// Light Specials (`lighttype_e`)
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LightKind {
    None,
    /// set light to new level instantly
    Set,
    /// fade light to new level over time
    Fade,
    /// flicker like a fire
    FireFlicker,
    /// smoothly fade between bright and dark, continously
    Glow,
    /// blink randomly between bright and dark
    Flash,
    /// blink between bright and dark, alternating
    Strobe,
}

impl Default for SectorLight {
    fn default() -> SectorLight {
        SectorLight {
            kind: LightKind::None,
            level: 64,
            chance: 0.5,
            dark_time: 0,
            bright_time: 0,
            sync: 0,
            step: 8,
        }
    }
}
