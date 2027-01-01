use crate::domain::{Condition, LabelOffset, RadScriptAction, ThingReference, WhenAppear};

/// All scripts of a level, `START_MAP` to `END_MAP`.
#[derive(Clone, Debug, PartialEq)]
pub struct RadScriptMap {
    /// In upper case.  `ALL` is for all levels.
    pub name: String,
    /// In the order of the text.  C++ had the newest one first.
    pub scripts: Vec<RadScript>,
}

/// Trigger Definition (Made up of actions)
/// (`rad_script_t`)
///
/// C++ also computed a checksum of some fields, to find the script of a saved
/// trigger.  This belongs to saved games.
#[derive(Clone, Debug, PartialEq)]
pub struct RadScript {
    /// When appears
    pub appear: WhenAppear,
    pub min_players: i32,
    pub max_players: i32,

    /// Map Coordinates
    pub x: f32,
    pub y: f32,
    pub z: f32,

    /// Trigger size.  A negative one means everywhere.
    pub radius_x: f32,
    pub radius_y: f32,
    /// `None` if the height does not matter.
    pub radius_z: Option<f32>,

    /// Script name
    pub name: Option<String>,
    /// Script tag (or 0 for none)
    pub tag: i32,

    /// ABSOLUTE mode: minimum players needed to trigger, -1 for ALL
    ///
    /// Always 1, because `NET_MODE` is ignored.
    pub absolute_required_players: i32,

    /// Initially disabled ?
    pub tagged_disabled: bool,
    /// Check for use.
    pub tagged_use: bool,
    /// Continues working ?
    pub tagged_independent: bool,
    /// Requires no player intervention ?
    pub tagged_immediate: bool,

    /// Tagged_Repeat info (normal if `None`)
    ///
    /// 0 is for ever (`REPEAT_FOREVER`).
    pub repeat_count: Option<i32>,
    /// In tics.
    pub repeat_delay: i32,

    // Optional conditions...
    pub on_death: Vec<OnDeath>,
    pub on_height: Vec<OnHeight>,
    pub conditions: Vec<Condition>,

    /// Path info: the names of the next scripts.  One of them is chosen at random.
    /// The last one in the text is the first here, so that the same random number
    /// chooses the same one as in C++.
    pub next_in_path: Vec<String>,
    /// The state of things which reach this script.
    pub path_event: Option<LabelOffset>,

    /// Set of states
    pub states: Vec<RadScriptState>,
}

/// A single RTS action, not unlike the ones for DDF things.
/// (`rts_state_t`)
#[derive(Clone, Debug, PartialEq)]
pub struct RadScriptState {
    /// duration in tics
    ///
    /// This is the time before the action.
    pub tics: i32,
    /// routine to be performed.  `None` only waits, or has the label
    /// (`RAD_ActNOP`).
    pub action: Option<RadScriptAction>,
    /// state's label
    pub label: Option<String>,
}

/// ONDEATH info
/// (`s_ondeath_t`)
#[derive(Clone, Debug, PartialEq)]
pub struct OnDeath {
    pub thing: ThingReference,
    /// threshhold: number of things still alive before the trigger can
    /// activate.  Defaults to zero (i.e. all of them must be dead).
    pub threshold: i32,
}

/// ONHEIGHT info
/// (`s_onheight_t`)
#[derive(Clone, Debug, PartialEq)]
pub struct OnHeight {
    /// Ceiling/Floor
    pub is_ceiling: bool,
    /// height range, trigger won't activate until sector's floor is
    /// within this range (inclusive).
    pub low: f32,
    pub high: f32,
    /// sector number, < 0 means use the trigger's location
    pub sector: i32,
}

impl RadScript {
    /// Without a place, this is a script for the whole map.
    pub fn new() -> RadScript {
        RadScript {
            appear: WhenAppear::ALWAYS,
            min_players: 0,
            max_players: RadScript::MAX_PLAYERS,
            x: 0.0,
            y: 0.0,
            z: 0.0,
            radius_x: -1.0,
            radius_y: -1.0,
            radius_z: None,
            name: None,
            tag: 0,
            absolute_required_players: 1,
            tagged_disabled: false,
            tagged_use: false,
            tagged_independent: false,
            tagged_immediate: false,
            repeat_count: None,
            repeat_delay: 0,
            on_death: Vec::new(),
            on_height: Vec::new(),
            conditions: Vec::new(),
            next_in_path: Vec::new(),
            path_event: None,
            states: Vec::new(),
        }
    }

    /// `MAXPLAYERS`
    pub const MAX_PLAYERS: i32 = 16;
}

impl Default for RadScript {
    fn default() -> RadScript {
        RadScript::new()
    }
}
