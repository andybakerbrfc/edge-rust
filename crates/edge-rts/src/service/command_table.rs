use edge_parse::domain::same_name;

/// Where a command can be used.
#[derive(Clone, Copy, PartialEq)]
pub enum Place {
    /// The command checks this itself, or it does not matter.
    Anywhere,
    /// outside any block
    OutsideMap,
    /// within RADIUS_TRIGGER block
    Trigger,
}

pub struct CommandRule {
    pub place: Place,
    pub name: &'static str,
    /// Number of parameters.  The command itself counts as one.
    pub min_pars: usize,
    pub max_pars: usize,
}

/// `radtrig_parsers`
const COMMANDS: &[(Place, &str, usize, usize)] = &[
    // directives...
    (Place::Anywhere, "#DEFINE", 3, 3),
    (Place::OutsideMap, "#VERSION", 2, 2),
    (Place::OutsideMap, "#CLEARALL", 1, 1),

    // basics...
    (Place::Anywhere, "START_MAP", 2, 2),
    (Place::Anywhere, "RADIUS_TRIGGER", 4, 6),
    (Place::Anywhere, "RECT_TRIGGER", 5, 7),
    (Place::Anywhere, "END_RADIUS_TRIGGER", 1, 1),
    (Place::Anywhere, "END_MAP", 1, 1),

    // properties...
    (Place::Trigger, "NAME", 2, 2),
    (Place::Trigger, "TAG", 2, 2),
    (Place::Trigger, "WHEN_APPEAR", 2, 2),
    (Place::Trigger, "WHEN_PLAYER_NUM", 2, 3),
    (Place::Trigger, "NET_MODE", 2, 3),
    (Place::Trigger, "TAGGED_REPEATABLE", 1, 3),
    (Place::Trigger, "TAGGED_USE", 1, 1),
    (Place::Trigger, "TAGGED_INDEPENDENT", 1, 1),
    (Place::Trigger, "TAGGED_IMMEDIATE", 1, 1),
    (Place::Trigger, "TAGGED_PLAYER_SPECIFIC", 1, 1),
    (Place::Trigger, "TAGGED_DISABLED", 1, 1),
    (Place::Trigger, "TAGGED_PATH", 2, 2),
    (Place::Trigger, "PATH_EVENT", 2, 2),
    (Place::Trigger, "ONDEATH", 2, 3),
    (Place::Trigger, "ONHEIGHT", 3, 4),
    (Place::Trigger, "ONCEILINGHEIGHT", 3, 4),
    (Place::Trigger, "ONCONDITION", 2, 2),

    // actions...
    (Place::Trigger, "TIP", 2, 5),
    (Place::Trigger, "TIP_LDF", 2, 5),
    (Place::Trigger, "TIP_GRAPHIC", 2, 5),
    (Place::Trigger, "TIP_SLOT", 2, 2),
    (Place::Trigger, "TIP_SET_POS", 3, 4),
    (Place::Trigger, "TIP_SET_COLOUR", 2, 3),
    (Place::Trigger, "TIP_SET_TRANS", 2, 3),
    (Place::Trigger, "TIP_SET_ALIGN", 2, 2),
    (Place::Trigger, "EXITLEVEL", 1, 2),
    (Place::Trigger, "SECRETEXIT", 1, 2),
    (Place::Trigger, "SPAWNTHING", 2, 22),
    (Place::Trigger, "SPAWNTHING_AMBUSH", 2, 22),
    (Place::Trigger, "SPAWNTHING_FLASH", 2, 22),
    (Place::Trigger, "PLAYSOUND", 2, 5),
    (Place::Trigger, "PLAYSOUND_BOSSMAN", 2, 5),
    (Place::Trigger, "KILLSOUND", 1, 1),
    (Place::Trigger, "HEALPLAYER", 2, 3),
    (Place::Trigger, "GIVEARMOUR", 3, 4),
    (Place::Trigger, "DAMAGEPLAYER", 2, 2),
    (Place::Trigger, "GIVE_BENEFIT", 2, 2),
    (Place::Trigger, "LOSE_BENEFIT", 2, 2),
    (Place::Trigger, "DAMAGE_MONSTERS", 3, 3),
    (Place::Trigger, "THING_EVENT", 3, 4),
    (Place::Trigger, "SKILL", 4, 4),
    (Place::Trigger, "GOTOMAP", 2, 3),
    (Place::Trigger, "HUB_EXIT", 3, 3),
    (Place::Trigger, "MOVE_SECTOR", 4, 5),
    (Place::Trigger, "LIGHT_SECTOR", 3, 4),
    (Place::Trigger, "ENABLE_SCRIPT", 2, 2),
    (Place::Trigger, "DISABLE_SCRIPT", 2, 2),
    (Place::Trigger, "ENABLE_TAGGED", 2, 2),
    (Place::Trigger, "DISABLE_TAGGED", 2, 2),
    (Place::Trigger, "ACTIVATE_LINETYPE", 3, 3),
    (Place::Trigger, "UNBLOCK_LINES", 2, 2),
    (Place::Trigger, "BLOCK_LINES", 2, 2),
    (Place::Trigger, "WAIT", 2, 2),
    (Place::Trigger, "JUMP", 2, 3),
    (Place::Trigger, "LABEL", 2, 2),
    (Place::Trigger, "SLEEP", 1, 1),
    (Place::Trigger, "RETRIGGER", 1, 1),
    (Place::Trigger, "CHANGE_TEX", 3, 5),
    (Place::Trigger, "CHANGE_MUSIC", 2, 2),
    (Place::Trigger, "SHOW_MENU", 2, 99),
    (Place::Trigger, "SHOW_MENU_LDF", 2, 99),
    (Place::Trigger, "MENU_STYLE", 2, 2),
    (Place::Trigger, "JUMP_ON", 3, 99),
    (Place::Trigger, "WAIT_UNTIL_DEAD", 2, 11),

    // old crud
    (Place::Trigger, "SECTORV", 4, 4),
    (Place::Trigger, "SECTORL", 3, 3),
];

/// Finds a command by its name in a script.
pub fn find_command(name: &str) -> Option<CommandRule> {
    let command = COMMANDS.iter().find(|command| same_name(name, command.1));
    command.map(|&(place, name, min_pars, max_pars)| CommandRule {
        place,
        name,
        min_pars,
        max_pars,
    })
}
