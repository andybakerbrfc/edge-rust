/// How much damage something does, and what happens to the object (`damage_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct Damage {
    /// nominal damage amount (required)
    pub nominal: f32,
    /// used for DAMAGE.MAX: when this is > 0, the damage is random
    /// between nominal and linear_max, where each value has equal
    /// probability.
    pub linear_max: f32,
    /// used for DAMAGE.ERROR: when this is > 0, the damage is the
    /// nominal value +/- this error amount, with a bell-shaped
    /// distribution (values near the nominal are much more likely than
    /// values at the outer extreme).
    pub error: f32,
    /// delay (in terms of tics) between damage application, e.g. 34
    /// would be once every second.  Only used for slime/crush damage.
    pub delay: i32,
    /// death message, names an entry in LANGUAGES.LDF
    pub obituary: String,
    // override labels for various states, if the object being damaged
    // has such a state then it is used instead of the normal ones
    // (PAIN, DEATH, OVERKILL).  Defaults to NULL.
    pub pain: Option<LabelOffset>,
    pub death: Option<LabelOffset>,
    pub overkill: Option<LabelOffset>,
    /// this flag says that the damage is unaffected by the player's
    /// armour -- and vice versa.
    pub no_armour: bool,
}

/// A label of states, and the number of states after it (`label_offset_c`).
///
/// -ACB- 2003/05/15: Moved this outside of damage_c. GCC and VC.NET have
/// different- and conflicting - issues with structs in structs
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LabelOffset {
    pub label: String,
    /// 0 for the state with the label.
    pub offset: i32,
}

impl Damage {
    /// For attacks, and for things which explode (`DEFAULT_Attack` and
    /// `DEFAULT_Mobj`).
    pub fn new() -> Damage {
        Damage {
            nominal: 0.0,
            linear_max: -1.0,
            error: -1.0,
            delay: 0,
            obituary: String::new(),
            pain: None,
            death: None,
            overkill: None,
            no_armour: false,
        }
    }

    /// For players without air (`DEFAULT_MobjChoke`).
    pub fn choking() -> Damage {
        Damage {
            nominal: 6.0,
            linear_max: 14.0,
            delay: 2 * 35,
            obituary: "OB_DROWN".to_owned(),
            no_armour: true,
            ..Damage::new()
        }
    }

    /// For sectors (`DEFAULT_Sector`).
    pub fn sector() -> Damage {
        Damage { delay: 31, ..Damage::new() }
    }
}

impl Default for Damage {
    fn default() -> Damage {
        Damage::new()
    }
}
