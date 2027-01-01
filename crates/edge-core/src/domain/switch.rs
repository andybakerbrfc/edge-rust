/// A wall switch (`switchdef_c`).
#[derive(Clone, Debug, PartialEq)]
pub struct Switch {
    pub name: String,
    pub on_texture: String,
    pub off_texture: String,
    /// The names of sounds.  They can contain wildcards, see
    /// [`Sound::find_all`](crate::domain::Sound::find_all).
    pub on_sound: Option<String>,
    pub off_sound: Option<String>,
    /// How long a button stays pressed, in tics.
    pub time: i32,
}

impl Switch {
    /// `BUTTONTIME`
    pub const DEFAULT_TIME: i32 = 35;

    /// A switch with the default values (`switchdef_c::Default`).
    pub fn new(name: String) -> Switch {
        Switch {
            name,
            on_texture: String::new(),
            off_texture: String::new(),
            on_sound: None,
            off_sound: None,
            time: Switch::DEFAULT_TIME,
        }
    }
}
