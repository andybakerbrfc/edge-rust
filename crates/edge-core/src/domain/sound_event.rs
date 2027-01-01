use crate::domain::flag_set::flag_set;
use crate::domain::{MobjId, PlayerId, Position, RadScriptId, SectorId, SoundId};

/// A sound starts or stops.
#[derive(Clone, Debug, PartialEq)]
pub enum SoundEvent {
    /// `S_StartFX`
    Started(SoundStart),
    /// All sounds of this source end (`S_StopFX`).
    Stopped(SoundSource),
    /// All sounds end, except those of the user interface (`S_StopLevelFX`).
    LevelStopped,
}

/// The parameters of `S_StartFX`.
#[derive(Clone, Debug, PartialEq)]
pub struct SoundStart {
    /// If several sounds have the same name, the simulation has already chosen one with
    /// [`Sound::choose`](crate::domain::Sound::choose).  Everybody then hears the same.
    pub sound: SoundId,
    pub role: SoundRole,
    pub source: SoundSource,
    /// Where the source is now.  `None` for the user interface.
    pub position: Option<Position>,
    /// The sound comes from here instead if `role` is the player whose view is displayed.
    /// This is only used for the launch sound of a projectile.
    pub own_source: Option<(SoundSource, Position)>,
    pub flags: SoundFlags,
}

/// Where a sound comes from.  C++ uses the address of the `position_c` for this.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum SoundSource {
    Interface,
    /// The sound moves with the object.
    Mobj(MobjId),
    /// The middle of a sector (`sector_t::sfx_origin`).
    Sector(SectorId),
    /// `rad_trigger_t::sfx_origin`
    RadScript(RadScriptId),
}

/// What a sound belongs to.
///
/// This is not yet the category (`sound_category_e`), because that depends on the
/// player whose view is displayed.  The simulation does not know about it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SoundRole {
    /// menus, tips
    Interface,
    /// pain, death, pickup
    Player(PlayerId),
    /// The weapon of a player.
    Weapon(PlayerId),
    Monster,
    /// all objects (esp. projectiles)
    Object,
    /// doors, lifts and map scripts
    Level,
}

flag_set! {
    /// FX Flags (`fx_flag_e`)
    SoundFlags {
        /// monster bosses: sound is not diminished by distance
        BOSS = 1 << 1;

        /// only play one instance of this sound at this location.
        SINGLE = 1 << 2;

        /// combine with FX_Single: the already playing sound is
        /// allowed to continue and the new sound it dropped.
        /// Without this flag: the playing sound is cut off.
        /// (has no effect without FX_Single).
        PRECIOUS = 1 << 3;
    }
}
