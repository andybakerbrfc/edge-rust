use edge_core::domain::{Angle, Position, ThingFlags, ThingTypeId};

/// Where and how an object appears (`spawnpoint_t`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpawnPoint {
    /// location on the map.  `z' can take the special values ONFLOORZ
    /// and ONCEILINGZ.
    pub position: Position,
    /// direction thing faces
    pub angle: Angle,
    pub vertical_angle: Angle,
    /// type of thing
    pub thing_type: Option<ThingTypeId>,
    /// certain flags (mainly MF_AMBUSH).
    pub flags: ThingFlags,
    /// tag number (from Hexen map format)
    pub tag: i32,
}
