/// An episode, or a game with a single one: its title and its intermission
/// screens (`gamedef_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    pub name: String,
    pub animations: Vec<IntermissionAnimation>,
    pub map_positions: Vec<MapPosition>,
    pub background: String,
    pub splat_graphic: String,
    /// The two graphics for "you are here".
    pub you_are_here: [String; 2],
    /// -AJA- 1999/10/22: background cameras.
    pub background_camera: String,
    pub music: i32,
    // The names of sounds.
    pub percent_sound: Option<String>,
    pub done_sound: Option<String>,
    pub end_map_sound: Option<String>,
    pub next_map_sound: Option<String>,
    pub accel_sound: Option<String>,
    pub frag_sound: Option<String>,
    pub first_map: String,
    pub name_graphic: String,
    pub title_graphics: Vec<String>,
    pub title_music: i32,
    /// How long each title graphic is shown, in tics.
    pub title_time: i32,
    pub special_music: i32,
    pub lighting: LightingModel,
}

/// The position of a level on the map of the intermission (`wi_mapposdef_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct MapPosition {
    pub name: String,
    pub x: i32,
    pub y: i32,
}

/// `wi_animdef_c`
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IntermissionAnimation {
    /// The animation is only shown with this level.  `None` for `WI_NORMAL`.
    pub level: Option<String>,
    pub frames: Vec<IntermissionFrame>,
}

/// `wi_framedef_c`
#[derive(Clone, Debug, PartialEq)]
pub struct IntermissionFrame {
    /// Name of pic to display.
    pub graphic: String,
    /// Tics on this frame
    pub tics: i32,
    // Position on screen where this goes
    pub x: i32,
    pub y: i32,
}

/// `lighting_model_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LightingModel {
    /// standard Doom shading
    Doom,
    /// Doom shading without the brighter N/S, darker E/W walls
    Doomish,
    /// flat lighting (no shading at all)
    Flat,
    /// vertex lighting
    Vertex,
    // `LMODEL_Invalid` is not needed in Rust:
    // Invalid (-ACB- 2003/10/06: MSVC wants the invalid value as part of the enum)
}

impl Game {
    /// A game with the default values (`gamedef_c::Default`).
    pub fn new(name: String) -> Game {
        Game {
            name,
            animations: Vec::new(),
            map_positions: Vec::new(),
            background: String::new(),
            splat_graphic: String::new(),
            you_are_here: [String::new(), String::new()],
            background_camera: String::new(),
            music: 0,
            percent_sound: None,
            done_sound: None,
            end_map_sound: None,
            next_map_sound: None,
            accel_sound: None,
            frag_sound: None,
            first_map: String::new(),
            name_graphic: String::new(),
            title_graphics: Vec::new(),
            title_music: 0,
            title_time: 4 * 35,
            special_music: 0,
            lighting: LightingModel::Doom,
        }
    }
}
