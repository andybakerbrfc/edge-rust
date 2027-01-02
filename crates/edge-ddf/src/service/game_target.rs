use edge_core::domain::{
    Definitions, Game, IntermissionAnimation, IntermissionFrame, LightingModel, MapPosition,
};
use edge_parse::domain::{Scanner, SourceProblem, find_choice, same_name};

use crate::service::entry_target::{EntryTarget, match_field};
use crate::service::value_reader::ValueReader;

fn find_game(games: &[Game], name: &str) -> Option<usize> {
    games.iter().position(|game| !name.is_empty() && same_name(&game.name, name))
}

impl EntryTarget for Game {
    const FILE: &str = "games.ddf";
    const LABEL: &str = "game";

    /// The animation which is not finished yet (`buffer_animdef`).
    type Notes = IntermissionAnimation;

    fn models(definitions: &mut Definitions) -> &mut Vec<Game> {
        &mut definitions.games
    }

    fn with_name(name: &str, reader: &ValueReader) -> Result<Game, SourceProblem> {
        let name = reader.name_or(name, "New game entry is missing a name!", "GAME_WITH_NO_NAME")?;
        Ok(Game::new(name))
    }

    fn shown_name(&self, _entry_name: &str) -> String {
        self.name.clone()
    }

    fn find(models: &[Game], new: &Game) -> Option<usize> {
        find_game(models, &new.name)
    }

    fn reset(&mut self, new: Game) {
        *self = Game { name: std::mem::take(&mut self.name), ..new };
    }

    fn set(
        &mut self,
        animation: &mut IntermissionAnimation,
        field: &str,
        value: &str,
        reader: &ValueReader,
    ) -> Result<bool, SourceProblem> {
        match_field!(field, {
            "TEMPLATE" => {
                let games = &reader.definitions().games;
                let message = format!("Unknown game template: '{value}'");
                let other = reader.template(games, find_game(games, value), message)?;
                *self = Game { name: std::mem::take(&mut self.name), ..other.clone() };
            },
            // handle some special fields...
            "TITLE_GRAPHIC" => self.title_graphics.push(value.to_owned()),
            "MAP" => self.map_positions.push(map_position(value, reader)?),
            "ANIM" => {
                if same_name(value, "#END") {
                    self.animations.push(std::mem::take(animation));
                } else {
                    add_frame(animation, value, reader)?;
                }
            },

            "INTERMISSION_GRAPHIC" => self.background = reader.lump_name(value)?,
            "INTERMISSION_CAMERA" => self.background_camera = value.to_owned(),
            "INTERMISSION_MUSIC" => reader.read_integer(value, &mut self.music)?,
            "SPLAT_GRAPHIC" => self.splat_graphic = reader.lump_name(value)?,
            "YAH1_GRAPHIC" => self.you_are_here[0] = reader.lump_name(value)?,
            "YAH2_GRAPHIC" => self.you_are_here[1] = reader.lump_name(value)?,
            "PERCENT_SOUND" => self.percent_sound = reader.sound_name(value)?,
            "DONE_SOUND" => self.done_sound = reader.sound_name(value)?,
            "ENDMAP_SOUND" => self.end_map_sound = reader.sound_name(value)?,
            "NEXTMAP_SOUND" => self.next_map_sound = reader.sound_name(value)?,
            "ACCEL_SOUND" => self.accel_sound = reader.sound_name(value)?,
            "FRAG_SOUND" => self.frag_sound = reader.sound_name(value)?,
            "FIRSTMAP" => self.first_map = reader.lump_name(value)?,
            "NAME_GRAPHIC" => self.name_graphic = reader.lump_name(value)?,
            "TITLE_MUSIC" => reader.read_integer(value, &mut self.title_music)?,
            "TITLE_TIME" => reader.read_time(value, &mut self.title_time)?,
            "SPECIAL_MUSIC" => reader.read_integer(value, &mut self.special_music)?,
            "LIGHTING" => {
                let models = [
                    ("DOOM", LightingModel::Doom),
                    ("DOOMISH", LightingModel::Doomish),
                    ("FLAT", LightingModel::Flat),
                    ("VERTEX", LightingModel::Vertex),
                ];
                match find_choice(value, &models) {
                    Some(model) => self.lighting = model,
                    None => {
                        reader.tolerate(format!("GAMES.DDF LIGHTING: Unknown model: {value}"))?;
                    }
                }
            },
        })
    }
}

/// C++ stores 9 characters of these names.
fn start_of_name(text: &str) -> String {
    text.chars().take(9).collect()
}

/// `#LEVEL:frame`, where the level is only used for the first frame, or a frame
/// (`DDF_GameGetAnim`).
fn add_frame(
    animation: &mut IntermissionAnimation,
    text: &str,
    reader: &ValueReader,
) -> Result<(), SourceProblem> {
    let mut frame = text;
    if let Some(command) = text.strip_prefix('#') {
        let parts = command.split_once(':').filter(|(level, _)| !level.is_empty());
        let Some((level, rest)) = parts.filter(|_| animation.frames.is_empty()) else {
            return Err(reader.problem(format!("Invalid # command: '{text}'")));
        };
        animation.level = Some(start_of_name(level));
        frame = rest;
    }

    let Some((graphic, rest)) = frame.split_once(':').filter(|(graphic, _)| !graphic.is_empty())
    else {
        return Err(reader.problem(format!("Bad frame def: '{frame}' (missing pic name)")));
    };
    let mut scanner = Scanner::new(rest);
    let numbers = (
        scanner.decimal(),
        scanner.character(':').decimal(),
        scanner.character(':').decimal(),
    );
    let (Some(tics), Some(x), Some(y)) = numbers else {
        return Err(reader.problem(format!("Bad frame definition: '{frame}'")));
    };
    animation.frames.push(IntermissionFrame { graphic: start_of_name(graphic), tics, x, y });
    Ok(())
}

/// `name:x:y` (`ParseMap`)
fn map_position(text: &str, reader: &ValueReader) -> Result<MapPosition, SourceProblem> {
    let Some((name, rest)) = text.split_once(':').filter(|(name, _)| !name.is_empty()) else {
        return Err(reader.problem(format!("Bad map def: '{text}' (missing level name)")));
    };
    let mut scanner = Scanner::new(rest);
    let (Some(x), Some(y)) = (scanner.decimal(), scanner.character(':').decimal()) else {
        return Err(reader.problem(format!("Bad map definition: '{text}'")));
    };
    Ok(MapPosition { name: start_of_name(name), x, y })
}
