use crate::domain::flag_set::flag_set;

/// What is known about a level besides its map (`mapdef_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub name: String,
    /// level description, a reference to languages.ldf
    pub description: String,
    pub name_graphic: String,
    pub lump_name: String,
    pub sky: String,
    pub surround: String,
    pub music: i32,
    /// In tics.
    pub par_time: i32,
    /// The name of a [`Game`](crate::domain::Game).
    pub episode: Option<String>,
    // flags come in two flavours: "force on" and "force off".  When not
    // forced, then the user is allowed to control it (not applicable to
    // all the flags, e.g. RESET_PLAYER).
    pub force_on: LevelSettings,
    pub force_off: LevelSettings,
    /// name of the next normal level
    pub next_map: String,
    /// name of the secret level
    pub secret_map: String,
    /// -KM- 1998/11/25 All lines with this trigger will be activated at
    /// the level start. (MAP07)
    pub auto_tag: i32,
    pub intermission: IntermissionStyle,
    // -KM- 1998/11/25 Generalised finales.
    /// Before the level.
    pub pre: Finale,
    /// After the level.
    pub end: Finale,
}

/// The texts and pictures before or after a level (`map_finaledef_c`).
///
/// -KM- 1998/11/25 Added generalised Finale type.
#[derive(Clone, Debug, PartialEq)]
pub struct Finale {
    // Text
    pub text: String,
    pub text_graphic: String,
    pub text_flat: String,
    pub text_speed: f32,
    pub text_wait: i32,
    /// The name of a colourmap.
    pub text_colourmap: Option<String>,
    // Pic
    pub graphics: Vec<String>,
    /// In tics.
    pub graphic_wait: i32,
    // Cast
    pub has_cast: bool,
    // Bunny
    pub has_bunny: bool,
    // Music
    pub music: i32,
}

/// `intermission_style_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IntermissionStyle {
    /// standard Doom intermission stats
    Doom,
    /// no stats at all
    None,
}

flag_set! {
    /// `mapsettings_e`
    LevelSettings {
        JUMPING = 1 << 0;
        MLOOK = 1 << 1;
        CHEATS = 1 << 3;
        ITEM_RESPAWN = 1 << 4;
        /// Fast Monsters
        FAST_MONSTERS = 1 << 5;
        /// Resurrect Monsters (else Teleport)
        RESURRECT_RESPAWN = 1 << 6;
        STRETCH_SKY = 1 << 7;
        /// True 3D Gameplay
        TRUE_3D = 1 << 8;
        /// Monsters can stomp players
        STOMP = 1 << 9;
        /// Make a bloody mess
        MORE_BLOOD = 1 << 10;
        RESPAWN = 1 << 11;
        AUTO_AIM = 1 << 12;
        AUTO_AIM_MLOOK = 1 << 13;
        /// Force player back to square #1
        RESET_PLAYER = 1 << 14;
        EXTRAS = 1 << 15;
        /// Limit zoom to certain weapons
        LIMIT_ZOOM = 1 << 16;
        SHADOWS = 1 << 17;
        HALOS = 1 << 18;
        CROUCHING = 1 << 19;
        /// Weapon recoil
        KICKING = 1 << 20;
        BOOM_COMPAT = 1 << 21;
        WEAPON_SWITCH = 1 << 22;
        /// (Only for demos!)
        NO_MONSTERS = 1 << 23;
        PASS_MISSILE = 1 << 24;
        TEAM_DAMAGE = 1 << 25;
    }
}

impl Level {
    /// A level with the default values (`mapdef_c::Default`).
    pub fn new(name: String) -> Level {
        Level {
            name,
            description: String::new(),
            name_graphic: String::new(),
            lump_name: String::new(),
            sky: String::new(),
            surround: String::new(),
            music: 0,
            par_time: 0,
            episode: None,
            force_on: LevelSettings::NONE,
            force_off: LevelSettings::NONE,
            next_map: String::new(),
            secret_map: String::new(),
            auto_tag: 0,
            intermission: IntermissionStyle::Doom,
            pre: Finale::default(),
            end: Finale::default(),
        }
    }
}

impl Default for Finale {
    fn default() -> Finale {
        Finale {
            text: String::new(),
            text_graphic: String::new(),
            text_flat: String::new(),
            text_speed: 3.0,
            text_wait: 150,
            text_colourmap: None,
            graphics: Vec::new(),
            graphic_wait: 0,
            has_cast: false,
            has_bunny: false,
            music: 0,
        }
    }
}
