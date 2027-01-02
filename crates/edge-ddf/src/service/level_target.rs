use edge_core::domain::{Definitions, Finale, IntermissionStyle, Level, LevelSettings};
use edge_parse::domain::{
    FlagChange, FlagName, SourceProblem, find_choice, find_user_flag, same_name,
};

use crate::service::entry_target::{EntryTarget, field_of_group, match_field};
use crate::service::value_reader::ValueReader;

/// `map_specials`
const SPECIALS: &[FlagName<LevelSettings>] = &[
    FlagName("JUMPING", LevelSettings::JUMPING, true),
    FlagName("MLOOK", LevelSettings::MLOOK, true),
    FlagName("FREELOOK", LevelSettings::MLOOK, true), // -AJA- backwards compat.
    FlagName("CHEATS", LevelSettings::CHEATS, true),
    FlagName("ITEM_RESPAWN", LevelSettings::ITEM_RESPAWN, true),
    FlagName("FAST_MONSTERS", LevelSettings::FAST_MONSTERS, true),
    FlagName("RESURRECT_RESPAWN", LevelSettings::RESURRECT_RESPAWN, true),
    FlagName("TELEPORT_RESPAWN", LevelSettings::RESURRECT_RESPAWN, false),
    FlagName("STRETCH_SKY", LevelSettings::STRETCH_SKY, true),
    FlagName("NORMAL_SKY", LevelSettings::STRETCH_SKY, false),
    FlagName("TRUE3D", LevelSettings::TRUE_3D, true),
    FlagName("ENEMY_STOMP", LevelSettings::STOMP, true),
    FlagName("MORE_BLOOD", LevelSettings::MORE_BLOOD, true),
    FlagName("NORMAL_BLOOD", LevelSettings::MORE_BLOOD, false),
    FlagName("RESPAWN", LevelSettings::RESPAWN, true),
    FlagName("AUTOAIM", LevelSettings::AUTO_AIM, true),
    FlagName("AA_MLOOK", LevelSettings::AUTO_AIM_MLOOK, true),
    FlagName("EXTRAS", LevelSettings::EXTRAS, true),
    FlagName("RESET_PLAYER", LevelSettings::RESET_PLAYER, true),
    FlagName("LIMIT_ZOOM", LevelSettings::LIMIT_ZOOM, true),
    FlagName("SHADOWS", LevelSettings::SHADOWS, true),
    FlagName("HALOS", LevelSettings::HALOS, true),
    FlagName("CROUCHING", LevelSettings::CROUCHING, true),
    FlagName("WEAPON_KICK", LevelSettings::KICKING, true),
    FlagName("BOOM_COMPAT", LevelSettings::BOOM_COMPAT, true),
];

impl EntryTarget for Level {
    const FILE: &str = "levels.ddf";
    const LABEL: &str = "level";

    type Notes = ();

    fn models(definitions: &mut Definitions) -> &mut Vec<Level> {
        &mut definitions.levels
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Level, SourceProblem> {
        let message = "New level entry is missing a name!";
        Ok(Level::new(reader.name_or(name, message, "LEVEL_WITH_NO_NAME")?))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    /// Earlier levels are never found: C++ ignores those without an episode, and
    /// sets the episodes only after all files are loaded.  See number 13 in
    /// `docs/observed-bugs.md`.
    fn find(_models: &[Level], _new: &Level) -> Option<usize> {
        // ignore maps with unknown episode_name
        None
    }

    fn reset(&mut self, new: Level) {
        *self = Level { name: std::mem::take(&mut self.name), ..new };
    }

    fn set(
        &mut self,
        _notes: &mut (),
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        if let Some(field) = field_of_group(field, "PRE") {
            return set_finale(&mut self.pre, field, value, reader);
        }
        if let Some(field) = field_of_group(field, "END") {
            return set_finale(&mut self.end, field, value, reader);
        }
        match_field!(field, {
            // No template is ever found, for the same reason as in `find`.
            "TEMPLATE" => {
                let levels = &reader.definitions().levels;
                reader.template(levels, None, format!("Unknown level template: '{value}'"))?;
            },
            // -AJA- ignore this for backwards compatibility
            "LIGHTING" => {},
            // -AJA- this needs special handling (it modifies TWO fields)
            "SPECIAL" => set_special(self, value, reader)?,

            "LUMPNAME" => self.lump_name = reader.lump_name(value)?,
            "DESCRIPTION" => self.description = value.to_owned(),
            "NAME_GRAPHIC" => self.name_graphic = reader.lump_name(value)?,
            "SKY_TEXTURE" => self.sky = reader.lump_name(value)?,
            "MUSIC_ENTRY" => reader.read_integer(value, &mut self.music)?,
            "SURROUND_FLAT" => self.surround = reader.lump_name(value)?,
            "NEXT_MAP" => self.next_map = reader.lump_name(value)?,
            "SECRET_MAP" => self.secret_map = reader.lump_name(value)?,
            "AUTOTAG" => reader.read_integer(value, &mut self.auto_tag)?,
            "PARTIME" => reader.read_time(value, &mut self.par_time)?,
            "EPISODE" => self.episode = Some(value.to_owned()),
            "STATS" => {
                let styles = [("DOOM", IntermissionStyle::Doom), ("NONE", IntermissionStyle::None)];
                match find_choice(value, &styles) {
                    Some(style) => self.intermission = style,
                    None => {
                        reader.tolerate(format!("DDF_LevelGetWistyle: Unknown stats: {value}"))?;
                    }
                }
            },
        })
    }

    fn finish(&mut self, _notes: &mut (), reader: &ValueReader) -> Result<(), SourceProblem> {
        // check stuff
        if self.episode.is_none() {
            return Err(reader.problem("Level entry must have an EPISODE name!"));
        }
        // TODO: check more stuff here...
        Ok(())
    }
}

/// `DDF_LevelGetSpecials`
fn set_special(level: &mut Level, text: &str, reader: &ValueReader) -> Result<(), SourceProblem> {
    // -AJA- 2000/02/02: reworked this for new system.

    // check for depreciated flags...
    if same_name(text, "TRANSLUCENCY") {
        reader.warn(format!("Level special '{text}' is deprecated."));
        return Ok(());
    }
    let (flag, on, off) = match find_user_flag(text, SPECIALS) {
        Some(FlagChange::Set(flag)) => (flag, true, false),
        Some(FlagChange::Clear(flag)) => (flag, false, true),
        Some(FlagChange::LeaveToUser(flag)) => (flag, false, false),
        None => {
            let message = format!("DDF_LevelGetSpecials: Unknown level special: {text}");
            return reader.tolerate(message);
        }
    };
    level.force_on.set(flag, on);
    level.force_off.set(flag, off);
    Ok(())
}

/// `finale_commands`
///
/// -KM- 1998/11/25 Finales are all go.
fn set_finale(
    finale: &mut Finale,
    field: &str,
    value: &str,
    reader: &ValueReader,
) -> Result<bool, SourceProblem> {
    match_field!(field, {
        "TEXT" => finale.text = value.to_owned(),
        "TEXT_GRAPHIC" => finale.text_graphic = reader.lump_name(value)?,
        "TEXT_FLAT" => finale.text_flat = reader.lump_name(value)?,
        "TEXT_SPEED" => finale.text_speed = reader.float(value)?,
        "TEXT_WAIT" => reader.read_integer(value, &mut finale.text_wait)?,
        "COLOURMAP" => finale.text_colourmap = Some(reader.colourmap_name(value)?),
        // Adds finale pictures to the level's list.
        "GRAPHIC" => finale.graphics.push(value.to_owned()),
        "GRAPHIC_WAIT" => reader.read_time(value, &mut finale.graphic_wait)?,
        "CAST" => finale.has_cast = reader.boolean(value)?,
        "BUNNY" => finale.has_bunny = reader.boolean(value)?,
        "MUSIC" => reader.read_integer(value, &mut finale.music)?,
    })
}
