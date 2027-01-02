use crate::domain::{Angle, ArmourKind, Benefit, LabelOffset, WhenAppear};

/// What a script does.  The name of the C++ function is `RAD_Act` and the name
/// here, unless another one is given.
///
/// The names of labels, things, levels and scripts are not checked.  They can be
/// defined later.
#[derive(Clone, Debug, PartialEq)]
pub enum RadScriptAction {
    Tip(Tip),
    /// `RAD_ActTipProps`
    TipProperties(TipProperties),
    SpawnThing(SpawnThing),
    /// `RAD_ActDamagePlayers`
    DamagePlayers { amount: f32 },
    /// Radius Heal Player Trigger
    HealPlayers { amount: f32, limit: f32 },
    /// Radius GiveArmour Player Trigger
    ArmourPlayers { kind: ArmourKind, amount: f32, limit: f32 },
    /// Radius Give/Lose Benefit.  `None` if it could not be read: this action does
    /// nothing.
    BenefitPlayers { benefit: Option<Benefit>, lose: bool },
    /// Radius Damage Monster Trigger
    DamageMonsters {
        thing: ThingReference,
        /// 0 for all.
        tag: i32,
        /// how much damage to do
        amount: f32,
    },
    /// Thing Event
    ThingEvent {
        thing: ThingReference,
        /// 0 for all.
        tag: i32,
        /// label to jump to
        label: LabelOffset,
    },
    /// Set Skill
    Skill {
        /// The easiest one is 0.
        skill: i32,
        respawn: bool,
        fast_monsters: bool,
    },
    /// Go to map
    GotoMap { map: String, skip_all: bool },
    /// `RAD_ActGotoMap` with `is_hub`
    HubExit { map: String, tag: i32 },
    /// Exit
    ExitLevel {
        /// exit time, in tics
        tics: i32,
        secret: bool,
    },
    /// Play Sound function
    PlaySound {
        /// `None` is silence.
        sound: Option<String>,
        x: f32,
        y: f32,
        z: ScriptHeight,
        /// `PSOUND_BossMan`
        boss_man: bool,
    },
    KillSound,
    /// Change Music function
    ChangeMusic {
        /// playlist entry number
        number: i32,
        /// whether to loop or not
        looping: bool,
    },
    /// Sector Vertical movement
    MoveSector {
        sector: SectorReference,
        /// Ceiling or Floor
        is_ceiling: bool,
        /// when true, add the value to current height.  Otherwise set it.
        relative: bool,
        value: f32,
    },
    /// Sector Light change
    LightSector {
        sector: SectorReference,
        /// when true, add the value to current light.  Otherwise set it.
        relative: bool,
        value: f32,
    },
    /// Enable/Disable
    EnableScript {
        script: ScriptReference,
        /// true to disable, false to enable
        disable: bool,
    },
    /// ActivateLine
    ActivateLinetype {
        /// line type
        line_type: i32,
        /// sector tag
        tag: i32,
    },
    /// UnblockLines
    UnblockLines { tag: i32 },
    BlockLines { tag: i32 },
    /// Jump
    Jump {
        label: String,
        /// chance that the jump is taken.
        chance: f32,
    },
    Sleep,
    Retrigger,
    /// Texture changing on lines/sectors
    ChangeTexture(ChangeTexture),
    ShowMenu {
        /// The title and the options are references to languages.
        use_ldf: bool,
        title: String,
        /// 9 at most.
        options: Vec<String>,
    },
    MenuStyle { style: String },
    /// Jumps to the label whose position is the result of the last menu.
    JumpOn {
        /// 9 at most.
        labels: Vec<String>,
    },
    /// WAIT_UNTIL_DEAD info
    WaitUntilDead {
        /// tag number to give the monsters which we'll wait on
        ///
        /// 70000 for the first of these actions, 70001 for the next one, and so on.
        /// Scripts which are replaced later also count.
        tag: i32,
        /// the DDF names of the monsters to wait for
        monsters: Vec<String>,
    },
}

/// `s_tip_t`
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub content: TipContent,
    /// display time, in ticks
    pub display_time: i32,
    /// play the TINK sound ?
    pub play_sound: bool,
}

/// tip text or graphic.
#[derive(Clone, Debug, PartialEq)]
pub enum TipContent {
    Text(String),
    /// A reference to languages.
    Ldf(String),
    Graphic {
        name: String,
        /// graphic scaling (1.0 is normal, higher is bigger).
        scale: f32,
    },
}

/// `s_tip_prop_t`.  `None` is for no change.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TipProperties {
    /// new slot number.  The first one is 0.
    pub slot: Option<i32>,
    /// tip position.  The whole screen is 1.0.
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub left_aligned: Option<bool>,
    /// tip color
    pub colour: Option<String>,
    /// translucency value (normally 1.0)
    pub translucency: Option<f32>,
    /// time (in tics) to reach target.
    pub time: i32,
}

impl TipProperties {
    /// `MAXTIPSLOT`
    pub const SLOTS: i32 = 45;
}

/// SpawnThing Function
/// (`s_thing_t`)
#[derive(Clone, Debug, PartialEq)]
pub struct SpawnThing {
    /// -AJA- 1999/09/11: since the RSCRIPT lump can be loaded before
    ///       DDF* lumps, we can't store a pointer to a mobjtype_c here
    ///       (and the mobjtypes can move about with later additions).
    pub thing: ThingReference,
    // spawn coordinates.
    pub x: f32,
    pub y: f32,
    pub z: ScriptHeight,
    pub angle: Angle,
    pub slope: f32,
    pub tag: i32,
    pub appear: WhenAppear,
    pub ambush: bool,
    pub spawn_effect: bool,
}

/// `s_changetex_t`
#[derive(Clone, Debug, PartialEq)]
pub struct ChangeTexture {
    /// what to change
    pub what: TexturePart,
    /// texture/flat name
    pub texture: String,
    /// tags used to find lines/sectors to change.  The `tag' value must
    /// match sector.tag for sector changers and line.tag for line
    /// changers.  The `subtag' value, if not 0, acts as a restriction:
    /// for sector changers, a line in the sector must match subtag, and
    /// for line changers, the sector on the given side must match the
    /// subtag.  Both are ignored for sky changers.
    pub tag: i32,
    pub subtag: i32,
}

/// `changetex_type_e`
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TexturePart {
    // right side of the line
    RightUpper,
    RightMiddle,
    RightLower,
    // left side of the line
    LeftUpper,
    LeftMiddle,
    LeftLower,
    /// the sky texture
    Sky,
    // sector floor or ceiling
    Floor,
    Ceiling,
}

/// The kind of thing a script is about.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ThingReference {
    /// thing's DDF name
    Name(String),
    /// thing's mapnumber
    Number(i32),
    /// `ANY`, where this is allowed.
    Any,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SectorReference {
    /// All sectors with this tag.
    Tag(i32),
    /// the exact sector number
    /// (deprecated, but kept for backwards compat).
    Number(i32),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ScriptReference {
    Name(String),
    /// All scripts with this tag.
    Tag(i32),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ScriptHeight {
    /// `ONFLOORZ`
    Floor,
    /// `ONCEILINGZ`
    Ceiling,
    At(f32),
}

impl From<f32> for ScriptHeight {
    /// As in C++, -2^31 means the floor and 2^31 the ceiling.
    fn from(z: f32) -> ScriptHeight {
        match z {
            -2147483648.0 => ScriptHeight::Floor,
            2147483648.0 => ScriptHeight::Ceiling,
            z => ScriptHeight::At(z),
        }
    }
}
