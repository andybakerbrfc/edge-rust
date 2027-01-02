/// What the automap shows (`automap_state_e`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AutomapOptions {
    /// draw the grid
    pub grid: bool,
    /// draw like Allmap powerup
    pub all_map: bool,
    /// draw all walls (like IDDT)
    pub walls: bool,
    /// draw all objects
    pub things: bool,
    /// follow the player
    pub follow: bool,
    /// rotate the map (disables grid)
    pub rotate: bool,
}

// NOTE: the bit numbers here must match the COAL API script
const GRID: i32 = 1 << 0;
const ALL_MAP: i32 = 1 << 1;
const WALLS: i32 = 1 << 2;
const THINGS: i32 = 1 << 3;
const FOLLOW: i32 = 1 << 4;
const ROTATE: i32 = 1 << 5;

impl AutomapOptions {
    /// The number which the scripts of the status bar get (part of `AM_GetState`).
    pub fn bits(&self) -> i32 {
        let bit = |set, bit| if set { bit } else { 0 };
        // nothing required for AMST_Allmap flag (no actual state)
        bit(self.grid, GRID)
            | bit(self.follow, FOLLOW)
            | bit(self.rotate, ROTATE)
            | bit(self.things, THINGS)
            | bit(self.walls, WALLS)
    }

    /// Part of `AM_SetState`
    pub fn from_bits(bits: i32) -> AutomapOptions {
        AutomapOptions {
            grid: bits & GRID != 0,
            all_map: bits & ALL_MAP != 0,
            walls: bits & WALLS != 0,
            things: bits & THINGS != 0,
            follow: bits & FOLLOW != 0,
            rotate: bits & ROTATE != 0,
        }
    }
}

impl Default for AutomapOptions {
    fn default() -> AutomapOptions {
        AutomapOptions::from_bits(FOLLOW)
    }
}
