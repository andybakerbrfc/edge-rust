//! Numbers which refer to other objects, where C++ has pointers.

/// A sector of the level (`sector_t *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SectorId(pub usize);

/// A convex part of a sector (`subsector_t *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SubsectorId(pub usize);

/// A line of the level (`line_t *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LineId(pub usize);

/// The position of a line type in [`Definitions::lines`](crate::domain::Definitions)
/// (`linetype_c *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct LineTypeId(pub usize);

/// The position of a sector type in
/// [`Definitions::sectors`](crate::domain::Definitions) (`sectortype_c *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SectorTypeId(pub usize);

/// The position of a weapon in
/// [`Definitions::weapons`](crate::domain::Definitions) (`weapondef_c *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WeaponId(pub usize);

/// A script of the level, which is also its trigger (`rad_script_t *` and
/// `rad_trigger_t *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RadScriptId(pub usize);

/// The position of a thing in [`Definitions::things`](crate::domain::Definitions)
/// (`mobjtype_c *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ThingTypeId(pub usize);

/// The position of an attack in
/// [`Definitions::attacks`](crate::domain::Definitions) (`atkdef_c *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct AttackId(pub usize);

/// The position of a sound in [`Definitions::sounds`](crate::domain::Definitions)
/// (`sfxdef_c *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SoundId(pub usize);

/// The number of a player, from 0 (`player_t *`).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PlayerId(pub usize);

/// A map object (`mobj_t *`).
///
/// Its place is used again after the object was deleted.  The generation then
/// differs, so an old `MobjId` never refers to the new object.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct MobjId {
    pub index: u32,
    pub generation: u32,
}
