use edge_core::domain::{
    Angle, ArmourKind, ChangeTexture, RadScript, RadScriptAction, ScriptHeight, ScriptReference,
    SectorReference, SpawnThing, TexturePart, Tip, TipContent, TipProperties, WhenAppear,
};
use edge_parse::domain::{SourceProblem, find_choice, read_benefit, read_sound_name, same_name};

use crate::service::command::{Command, split_keyword, text_or_name, unquote};

const TICRATE: i32 = 35;

const MAXHEALTH: f32 = 200.0;
const MAXARMOUR: f32 = 200.0;

/// `RAD_CheckForArmourType`
const ARMOURS: &[(&str, ArmourKind)] = &[
    ("GREEN", ArmourKind::Green),
    ("BLUE", ArmourKind::Blue),
    ("PURPLE", ArmourKind::Purple),
    ("YELLOW", ArmourKind::Yellow),
    ("RED", ArmourKind::Red),
];

/// `RAD_CheckForChangetexType`
const TEXTURE_PARTS: &[(&str, TexturePart)] = &[
    ("LEFT_UPPER", TexturePart::LeftUpper),
    ("LEFT_MIDDLE", TexturePart::LeftMiddle),
    ("LEFT_LOWER", TexturePart::LeftLower),
    ("RIGHT_UPPER", TexturePart::RightUpper),
    ("RIGHT_MIDDLE", TexturePart::RightMiddle),
    ("RIGHT_LOWER", TexturePart::RightLower),
    ("FLOOR", TexturePart::Floor),
    ("CEILING", TexturePart::Ceiling),
    ("SKY", TexturePart::Sky),
];

type Result<T> = std::result::Result<T, SourceProblem>;

/// Reads an action.  The place of the `script` is used if an action has none.
pub fn read_action(command: &Command, script: &RadScript) -> Result<RadScriptAction> {
    let pars = command.parameters;
    let written = command.written;
    Ok(match command.name {
        "TIP" | "TIP_LDF" | "TIP_GRAPHIC" => RadScriptAction::Tip(read_tip(command)?),
        "TIP_SLOT" | "TIP_SET_POS" | "TIP_SET_COLOUR" | "TIP_SET_TRANS" | "TIP_SET_ALIGN" => {
            RadScriptAction::TipProperties(read_tip_properties(command)?)
        }

        // ExitLevel
        // ExitLevel <wait time>
        //
        // SecretExit
        // SecretExit <wait time>
        "EXITLEVEL" | "SECRETEXIT" => RadScriptAction::ExitLevel {
            tics: command.get(0).map_or(Ok(10), |text| command.time(text, 10))?,
            secret: command.name == "SECRETEXIT",
        },

        "SPAWNTHING" | "SPAWNTHING_AMBUSH" | "SPAWNTHING_FLASH" => {
            RadScriptAction::SpawnThing(read_spawn_thing(command, script)?)
        }
        "PLAYSOUND" | "PLAYSOUND_BOSSMAN" => read_play_sound(command, script)?,
        "KILLSOUND" => RadScriptAction::KillSound,

        // HealPlayer <amount>
        // HealPlayer <amount> <limit>
        //
        // FIXME: use the benefit system
        "HEALPLAYER" => {
            let (amount, limit) = read_amount(command, 0, "Health", MAXHEALTH)?;
            RadScriptAction::HealPlayers { amount, limit }
        }
        // GiveArmour <type> <amount>
        // GiveArmour <type> <amount> <limit>
        //
        // FIXME: use the benefit system
        "GIVEARMOUR" => {
            let message = || command.problem(format!("Unknown armour type: {}", pars[0]));
            let kind = find_choice(&pars[0], ARMOURS).ok_or_else(message)?;
            let (amount, limit) = read_amount(command, 1, "Armour", MAXARMOUR)?;
            RadScriptAction::ArmourPlayers { kind, amount, limit }
        }
        // DamagePlayer <amount>
        "DAMAGEPLAYER" => RadScriptAction::DamagePlayers { amount: command.float(&pars[0])? },
        // Give_Benefit  <benefit>
        //   or
        // Lose_Benefit  <benefit>
        "GIVE_BENEFIT" | "LOSE_BENEFIT" => {
            let weapons = &command.definitions.weapons;
            let read = read_benefit(&pars[0], weapons, &|message| command.tolerate(message))?;
            RadScriptAction::BenefitPlayers {
                // The fist is not chosen, see number 18 in `docs/observed-bugs.md`.
                benefit: read.map(|read| read.benefit),
                lose: command.name == "LOSE_BENEFIT",
            }
        }

        // Damage_Monsters <monster> <amount>
        //
        // keyword parameters:
        //   TAG=<num>
        //
        // The monster can be 'ANY' to match all monsters.
        "DAMAGE_MONSTERS" => RadScriptAction::DamageMonsters {
            thing: command.thing_or_any(&pars[0])?,
            amount: command.float(&pars[1])?,
            tag: command.tag_option(2)?,
        },
        // Thing_Event <thing> <label>
        //
        // keyword parameters:
        //   TAG=<num>
        //
        // The thing can be 'ANY' to match all things.
        "THING_EVENT" => RadScriptAction::ThingEvent {
            thing: command.thing_or_any(&pars[0])?,
            label: command.label(&pars[1])?,
            tag: command.tag_option(2)?,
        },

        // Skill <skill> <respawn> <fastmonsters>
        "SKILL" => RadScriptAction::Skill {
            skill: command.integer(&pars[0])?.wrapping_sub(1),
            respawn: command.boolean(&pars[1])?,
            fast_monsters: command.boolean(&pars[2])?,
        },
        // GotoMap <map>
        // GotoMap <map> SKIP_ALL
        // GotoMap <map> HUB
        "GOTOMAP" => {
            let flag = command.get(1);
            let skip_all = flag.is_some_and(|flag| same_name(flag, "SKIP_ALL"));
            if let Some(flag) = flag.filter(|_| !skip_all) {
                command.tolerate(format!("{written}: unknown flag '{flag}'."))?;
            }
            RadScriptAction::GotoMap { map: pars[0].clone(), skip_all }
        }
        // HubExit <map> <tag>
        "HUB_EXIT" => {
            RadScriptAction::HubExit { map: pars[0].clone(), tag: command.integer(&pars[1])? }
        }

        "MOVE_SECTOR" | "SECTORV" => {
            // MoveSector <tag> <amount> <ceil or floor>
            // MoveSector <tag> <amount> <ceil or floor> ABSOLUTE
            //
            // backwards compatibility:
            //   SectorV <sector> <amount> <ceil or floor>
            let number = command.integer(&pars[0])?;
            let value = command.float(&pars[1])?;
            let is_ceiling = match pars[2].as_str() {
                text if same_name(text, "FLOOR") => false,
                text if same_name(text, "CEILING") => true,
                text => !command.boolean(text)?,
            };
            let (sector, relative) = read_sector(command, number, 3)?;
            RadScriptAction::MoveSector { sector, is_ceiling, relative, value }
        }
        "LIGHT_SECTOR" | "SECTORL" => {
            // LightSector <tag> <amount>
            // LightSector <tag> <amount> ABSOLUTE
            //
            // backwards compatibility:
            //   SectorL <sector> <amount>
            let number = command.integer(&pars[0])?;
            let value = command.float(&pars[1])?;
            let (sector, relative) = read_sector(command, number, 2)?;
            RadScriptAction::LightSector { sector, relative, value }
        }

        // Enable_Script  <script name>
        // Disable_Script <script name>
        "ENABLE_SCRIPT" | "DISABLE_SCRIPT" => RadScriptAction::EnableScript {
            script: ScriptReference::Name(pars[0].clone()),
            disable: command.name == "DISABLE_SCRIPT",
        },
        // Enable_Tagged  <tag num>
        // Disable_Tagged <tag num>
        "ENABLE_TAGGED" | "DISABLE_TAGGED" => {
            let tag = command.integer(&pars[0])?;
            if tag <= 0 {
                return Err(command.problem(format!("Bad tag value: {}", pars[0])));
            }
            let disable = command.name == "DISABLE_TAGGED";
            RadScriptAction::EnableScript { script: ScriptReference::Tag(tag), disable }
        }
        // Activate_LineType <linetype> <tag>
        "ACTIVATE_LINETYPE" => RadScriptAction::ActivateLinetype {
            line_type: command.integer(&pars[0])?,
            tag: command.integer(&pars[1])?,
        },
        // Unblock_Lines <tag>
        "UNBLOCK_LINES" => RadScriptAction::UnblockLines { tag: command.integer(&pars[0])? },
        // Block_Lines <tag>
        "BLOCK_LINES" => RadScriptAction::BlockLines { tag: command.integer(&pars[0])? },

        // Jump <label>
        // Jump <label> <random chance>
        "JUMP" => RadScriptAction::Jump {
            label: pars[0].clone(),
            chance: command.get(1).map_or(Ok(1.0), |text| command.percent(text))?,
        },
        "SLEEP" => RadScriptAction::Sleep,
        "RETRIGGER" => {
            if !script.tagged_independent {
                let message = format!("{written} can only be used with TAGGED_INDEPENDENT.");
                return Err(command.problem(message));
            }
            RadScriptAction::Retrigger
        }

        "CHANGE_TEX" => RadScriptAction::ChangeTexture(read_change_texture(command)?),
        // ChangeMusic <playlist num>
        "CHANGE_MUSIC" => {
            RadScriptAction::ChangeMusic { number: command.integer(&pars[0])?, looping: true }
        }

        // Show_Menu     <title> <option1> ...
        // Show_Menu_LDF <title> <option1> ...
        "SHOW_MENU" | "SHOW_MENU_LDF" => {
            if pars.len() > 10 {
                let message = format!("{written}: too many option strings (limit is 9)");
                return Err(command.problem(message));
            }
            RadScriptAction::ShowMenu {
                use_ldf: command.name == "SHOW_MENU_LDF",
                title: text_or_name(&pars[0]),
                options: pars[1..].iter().map(|text| text_or_name(text)).collect(),
            }
        }
        // Menu_Style  <style>
        "MENU_STYLE" => RadScriptAction::MenuStyle { style: text_or_name(&pars[0]) },
        // Jump_On <VAR> <label1> <label2> ...
        //
        // "MENU" is the only variable supported so far.
        "JUMP_ON" => {
            if pars.len() > 10 {
                let message = format!("{written}: too many labels (limit is 9)");
                return Err(command.problem(message));
            }
            if !same_name(&pars[0], "MENU") {
                let variable = &pars[0];
                let message = format!("{written}: Unknown variable '{variable}' (should be MENU)");
                return Err(command.problem(message));
            }
            RadScriptAction::JumpOn { labels: pars[1..].to_vec() }
        }
        // WaitUntilDead <monster> ...
        "WAIT_UNTIL_DEAD" => {
            if pars.len() > 10 {
                let message = format!("{written}: too many monsters (limit is 10)");
                return Err(command.problem(message));
            }
            // RadScriptService::load sets the tag, because it must be different in all files
            RadScriptAction::WaitUntilDead { tag: 0, monsters: pars.to_vec() }
        }
        name => unreachable!("{name} is in the table of commands, but is not an action"),
    })
}

/// Tip "<text>"
/// Tip "<text>" <time>
/// Tip "<text>" <time> <has sound>
/// Tip "<text>" <time> <has sound> <scale>
///
/// (likewise for Tip_LDF)
/// (likewise for Tip_Graphic)
fn read_tip(command: &Command) -> Result<Tip> {
    let text = &command.parameters[0];
    let mut content = match command.name {
        "TIP_GRAPHIC" => TipContent::Graphic { name: text.clone(), scale: 1.0 },
        "TIP_LDF" => TipContent::Ldf(text.clone()),
        _ => match unquote(text) {
            Some(text) => TipContent::Text(text),
            None => return Err(command.problem("Needed string for TIP command.")),
        },
    };
    let time = 3 * TICRATE;
    let display_time = command.get(1).map_or(Ok(time), |text| command.time(text, time))?;
    let play_sound = command.get(2).map_or(Ok(false), |text| command.boolean(text))?;
    if let Some(text) = command.get(3) {
        let TipContent::Graphic { scale, .. } = &mut content else {
            let message =
                format!("{}: scale value only works with TIP_GRAPHIC.", command.written);
            return Err(command.problem(message));
        };
        *scale = command.float(text)?;
    }
    Ok(Tip { content, display_time, play_sound })
}

fn read_tip_properties(command: &Command) -> Result<TipProperties> {
    let pars = command.parameters;
    let time = |index| command.get(index).map_or(Ok(0), |text| command.time(text, 0));
    // Default tip properties (position, colour, etc)
    let mut tip = TipProperties::default();
    match command.name {
        // Tip_Slot <slotnum>
        "TIP_SLOT" => {
            let slot = command.integer(&pars[0])?;
            let slots = TipProperties::SLOTS;
            if slot < 1 || slot > slots {
                let message = format!("Bad tip slot '{slot}' -- must be between 1-{slots}");
                return Err(command.problem(message));
            }
            tip.slot = Some(slot - 1);
        }
        // Tip_Set_Pos <x> <y>
        // Tip_Set_Pos <x> <y> <time>
        "TIP_SET_POS" => {
            tip.x = Some(command.any_percent(&pars[0])?);
            tip.y = Some(command.any_percent(&pars[1])?);
            tip.time = time(2)?;
        }
        // Tip_Set_Colour <color>
        // Tip_Set_Colour <color> <time>
        "TIP_SET_COLOUR" => {
            tip.colour = Some(pars[0].clone());
            tip.time = time(1)?;
        }
        // Tip_Set_Trans <translucency>
        // Tip_Set_Trans <translucency> <time>
        "TIP_SET_TRANS" => {
            tip.translucency = Some(command.percent(&pars[0])?);
            tip.time = time(1)?;
        }
        // Tip_Set_Align  CENTER/LEFT
        _ => {
            let choices = [("CENTER", false), ("CENTRE", false), ("LEFT", true)];
            tip.left_aligned = find_choice(&pars[0], &choices);
            if tip.left_aligned.is_none() {
                command.tolerate(format!("TIP_POS: unknown justify method '{}'", pars[0]))?;
            }
        }
    }
    Ok(tip)
}

/// SpawnThing <thingid>
/// SpawnThing <thingid> <angle>
/// SpawnThing <thingid> <x> <y>
/// SpawnThing <thingid> <x> <y> <angle>
/// SpawnThing <thingid> <x> <y> <angle> <z>
/// SpawnThing <thingid> <x> <y> <angle> <z> <slope>
///
/// (likewise for SpawnThing_Ambush)
/// (likewise for SpawnThing_Flash)
///
/// Keyword parameters (after all positional parameters)
///   X=<num>
///   Y=<num>
///   Z=<num>
///   ANGLE=<num>
///   SLOPE=<num>
///   TAG=<num>
///   WHEN=<when-appear>
///
/// -ACB- 1998/08/06 Use mobjtype_c linked list
/// -AJA- 1999/09/11: Extra fields for Z and slope.
///
/// -AJA- 1999/09/11: Reworked for spawning things at Z.
fn read_spawn_thing(command: &Command, script: &RadScript) -> Result<SpawnThing> {
    let mut pars = command.parameters;
    // set defaults
    let mut spawn = SpawnThing {
        // get map thing
        thing: command.thing(&pars[0])?,
        x: script.x,
        y: script.y,
        z: script.radius_z.map_or(ScriptHeight::Floor, |radius| (script.z - radius).into()),
        angle: Angle::ZERO,
        slope: 0.0,
        tag: 0,
        appear: WhenAppear::ALWAYS,
        ambush: command.name == "SPAWNTHING_AMBUSH",
        spawn_effect: command.name == "SPAWNTHING_FLASH",
    };

    // handle keyword parameters
    while let [_, .., last] = pars
        && last.contains('=')
    {
        set_spawn_keyword(command, last, &mut spawn)?;
        pars = &pars[..pars.len() - 1];
    }

    // get angle
    let angle = if pars.len() == 2 { pars.get(1) } else { pars.get(3) };
    if let Some(angle) = angle {
        spawn.angle = read_angle(command, angle)?;
    }
    // check for x, y, z, slope
    if let [_, x, y, ..] = pars {
        spawn.x = command.float(x)?;
        spawn.y = command.float(y)?;
    }
    if let Some(z) = pars.get(4) {
        spawn.z = command.float(z)?.into();
    }
    if let Some(slope) = pars.get(5) {
        // FIXME: Merge with DDF_MainGetSlope someday.
        spawn.slope = command.float(slope)? / 45.0;
    }
    Ok(spawn)
}

/// `HandleSpawnKeyword`
fn set_spawn_keyword(command: &Command, text: &str, spawn: &mut SpawnThing) -> Result<()> {
    let value = |keyword| split_keyword(text, keyword);
    if let Some(x) = value("X=") {
        spawn.x = command.float(x)?;
    } else if let Some(y) = value("Y=") {
        spawn.y = command.float(y)?;
    } else if let Some(z) = value("Z=") {
        spawn.z = command.float(z)?.into();
    } else if let Some(tag) = value("TAG=") {
        spawn.tag = command.integer(tag)?;
    } else if let Some(angle) = value("ANGLE=") {
        spawn.angle = read_angle(command, angle)?;
    } else if let Some(slope) = value("SLOPE=") {
        spawn.slope = command.float(slope)? / 45.0;
    } else if let Some(appear) = value("WHEN=") {
        spawn.appear = command.when_appear(appear)?;
    } else {
        return Err(command.problem(format!("SPAWN_THING: unknown keyword parameter: {text}")));
    }
    Ok(())
}

/// Degrees up to 360, and larger numbers in 1/65536 of a turn.
fn read_angle(command: &Command, text: &str) -> Result<Angle> {
    let value = command.integer(text)?;
    if value.unsigned_abs() <= 360 {
        return Ok(Angle::from_degrees(value as f32));
    }
    Ok(Angle((value as u32) << 16))
}

/// PlaySound <soundid>
/// PlaySound <soundid> <x> <y>
/// PlaySound <soundid> <x> <y> <z>
///
/// (likewise for PlaySound_BossMan)
///
/// -AJA- 1999/09/12: Reworked for playing sound at specific Z.
fn read_play_sound(command: &Command, script: &RadScript) -> Result<RadScriptAction> {
    let pars = command.parameters;
    if pars.len() == 2 {
        let message = format!("{}: Wrong number of parameters.", command.written);
        return Err(command.problem(message));
    }
    let sounds = &command.definitions.sounds;
    let sound = read_sound_name(&pars[0], sounds, &|message| command.tolerate(message))?;
    let (mut x, mut y) = (script.x, script.y);
    let mut z = script.radius_z.map_or(ScriptHeight::Floor, |_| script.z.into());
    if let [_, new_x, new_y, ..] = pars {
        x = command.float(new_x)?;
        y = command.float(new_y)?;
    }
    if let Some(new_z) = pars.get(3) {
        z = command.float(new_z)?.into();
    }
    let boss_man = command.name == "PLAYSOUND_BOSSMAN";
    Ok(RadScriptAction::PlaySound { sound, x, y, z, boss_man })
}

/// An amount of health or armour, and its limit in the next parameter.
fn read_amount(command: &Command, index: usize, what: &str, max: f32) -> Result<(f32, f32)> {
    let amount = command.float(&command.parameters[index])?;
    let limit = command.get(index + 1).map_or(Ok(max), |text| command.float(text))?;
    if limit < 0.0 || limit > max {
        return Err(command.problem(format!("{what} limit out of range: {limit:.1}")));
    }
    if amount < 0.0 || amount > limit {
        return Err(command.problem(format!("{what} value out of range: {amount:.1}")));
    }
    Ok((amount, limit))
}

/// The sector of an action, and true if the action is relative.  `index` is where
/// `ABSOLUTE` can be.
fn read_sector(command: &Command, number: i32, index: usize) -> Result<(SectorReference, bool)> {
    let written = command.written;
    if matches!(command.name, "SECTORV" | "SECTORL") {
        return Ok((SectorReference::Number(number), true));
    }
    if number == 0 {
        return Err(command.problem(format!("{written}: Invalid tag number: {number}")));
    }
    let mut relative = true;
    if let Some(text) = command.get(index) {
        relative = !same_name(text, "ABSOLUTE");
        if relative {
            command.tolerate(format!("{written}: expected 'ABSOLUTE' but got '{text}'."))?;
        }
    }
    Ok((SectorReference::Tag(number), relative))
}

/// Change_Tex <where> <texname>
/// Change_Tex <where> <texname> <tag>
/// Change_Tex <where> <texname> <tag> <subtag>
fn read_change_texture(command: &Command) -> Result<ChangeTexture> {
    let pars = command.parameters;
    let texture = pars[1].clone();
    if texture.chars().count() > 8 {
        let message = format!("{}: Texture name too long: {texture}", command.written);
        return Err(command.problem(message));
    }
    let message = || command.problem(format!("Unknown ChangeTex type '{}'", pars[0]));
    Ok(ChangeTexture {
        what: find_choice(&pars[0], TEXTURE_PARTS).ok_or_else(message)?,
        texture,
        tag: command.get(2).map_or(Ok(0), |text| command.integer(text))?,
        subtag: command.get(3).map_or(Ok(0), |text| command.integer(text))?,
    })
}
