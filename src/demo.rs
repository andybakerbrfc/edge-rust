//! Records and plays demos of the game with the crate `edge-demo`.

use std::ffi::c_int;
use std::fmt::Display;
use std::fs::File;
use std::path::Path;

use edge_demo::adapter::{BinaryDemoAdapter, TextDemoAdapter};
use edge_demo::domain::{
    Demo, DemoFormat, DemoHeader, DemoPlayer, GameOption, PlayerKind, TicCommand,
};
use edge_demo::port::{
    InboundDemoPort, InboundGamePort, OutboundDemoPort, OutboundGamePort, PendingAction,
};
use edge_demo::service::{DemoService, PlaybackDemoService, RecordingDemoService};

use crate::bridge::{self, bridge_command_t, bridge_level_t};
use crate::random;
use crate::settings::gameflags_t;

/// The game in the C++ code.
struct BridgeGameAdapter {
    files: Vec<String>,
    seed: c_int,
}

impl InboundGamePort for BridgeGameAdapter {
    fn level_time(&self) -> Option<i32> {
        Some(bridge::bridge_level_time()).filter(|&time| time >= 0)
    }

    fn pending_action(&self) -> PendingAction {
        match bridge::bridge_pending_action() {
            0 => PendingAction::None,
            2 => PendingAction::ExitLevel,
            3 => PendingAction::AbandonGame,
            _ => PendingAction::Continue,
        }
    }

    fn header(&self) -> DemoHeader {
        let level = bridge::level();
        DemoHeader {
            engine: env!("CARGO_PKG_VERSION").to_owned(),
            files: self.files.clone(),
            level: bridge::level_name(),
            skill: level.skill + 1,
            deathmatch: level.deathmatch,
            seed: self.seed,
            players: bridge::next_commands()
                .iter()
                .map(|command| DemoPlayer {
                    number: command.player as u8,
                    kind: if command.is_bot { PlayerKind::Bot } else { PlayerKind::Human },
                })
                .collect(),
            options: game_options(&level, !bridge::settings().nosound),
        }
    }

    fn next_commands(&self) -> Vec<TicCommand> {
        bridge::next_commands()
            .iter()
            .map(|command| TicCommand {
                player: command.player as u8,
                forward: command.forwardmove,
                side: command.sidemove,
                upward: command.upwardmove,
                turn: command.angleturn,
                look: command.mlookturn,
                buttons: command.buttons,
                extended_buttons: command.extbuttons,
            })
            .collect()
    }

    fn effects_random(&self) -> u8 {
        random::misc_state()
    }

    fn state_hash(&self) -> u64 {
        bridge::bridge_state_hash()
    }
}

impl OutboundGamePort for BridgeGameAdapter {
    fn set_next_commands(&self, commands: &[TicCommand]) {
        for command in commands {
            bridge::set_next_command(&bridge_command_t {
                player: command.player.into(),
                is_bot: false, // not used here
                angleturn: command.turn,
                mlookturn: command.look,
                forwardmove: command.forward,
                sidemove: command.side,
                upwardmove: command.upward,
                buttons: command.buttons,
                extbuttons: command.extended_buttons,
            });
        }
    }

    fn set_effects_random(&self, state: u8) {
        random::set_misc_state(state);
    }
}

/// Everything which can change how the game goes on, apart from skill and
/// deathmatch.  The names are those of the C++ code.
fn game_options(level: &bridge_level_t, sound: bool) -> Vec<GameOption> {
    // names all fields, so that a new one cannot be forgotten
    let gameflags_t {
        nomonsters,
        fastparm,
        respawn,
        res_respawn,
        itemrespawn,
        true3dgameplay,
        menu_grav,
        more_blood,
        jump,
        crouch,
        mlook,
        autoaim,
        cheats,
        have_extra,
        limit_zoom,
        shadows,
        halos,
        edge_compat,
        kicking,
        weapon_switch,
        pass_missile,
        team_damage,
    } = level.flags.clone();
    [
        ("nomonsters", nomonsters.into()),
        ("fastparm", fastparm.into()),
        ("respawn", respawn.into()),
        ("res_respawn", res_respawn.into()),
        ("itemrespawn", itemrespawn.into()),
        ("true3dgameplay", true3dgameplay.into()),
        ("menu_grav", menu_grav),
        ("more_blood", more_blood.into()),
        ("jump", jump.into()),
        ("crouch", crouch.into()),
        ("mlook", mlook.into()),
        ("autoaim", autoaim),
        ("cheats", cheats.into()),
        ("have_extra", have_extra.into()),
        ("limit_zoom", limit_zoom.into()),
        ("shadows", shadows.into()),
        ("halos", halos.into()),
        ("edge_compat", edge_compat.into()),
        ("kicking", kicking.into()),
        ("weapon_switch", weapon_switch.into()),
        ("pass_missile", pass_missile.into()),
        ("team_damage", team_damage.into()),
        ("aggression", level.aggression),
        ("goobers", level.goobers),
        // choosing sounds takes random numbers for effects during a tic
        ("sound", sound.into()),
    ]
    .map(|(name, value)| GameOption {
        name: name.to_owned(),
        value,
    })
    .into()
}

/// The opposite of [`game_options`].  Returns the level, and whether sound is on.
fn read_game_options(options: &[GameOption]) -> Result<(bridge_level_t, bool), String> {
    let mut level = bridge_level_t::default();
    let mut sound = false;
    for GameOption { name, value } in options {
        let value = *value;
        let on = value != 0;
        let flags = &mut level.flags;
        match name.as_str() {
            "nomonsters" => flags.nomonsters = on,
            "fastparm" => flags.fastparm = on,
            "respawn" => flags.respawn = on,
            "res_respawn" => flags.res_respawn = on,
            "itemrespawn" => flags.itemrespawn = on,
            "true3dgameplay" => flags.true3dgameplay = on,
            "menu_grav" => flags.menu_grav = value,
            "more_blood" => flags.more_blood = on,
            "jump" => flags.jump = on,
            "crouch" => flags.crouch = on,
            "mlook" => flags.mlook = on,
            "autoaim" => flags.autoaim = value,
            "cheats" => flags.cheats = on,
            "have_extra" => flags.have_extra = on,
            "limit_zoom" => flags.limit_zoom = on,
            "shadows" => flags.shadows = on,
            "halos" => flags.halos = on,
            "edge_compat" => flags.edge_compat = on,
            "kicking" => flags.kicking = on,
            "weapon_switch" => flags.weapon_switch = on,
            "pass_missile" => flags.pass_missile = on,
            "team_damage" => flags.team_damage = on,
            "aggression" => level.aggression = value,
            "goobers" => level.goobers = value,
            "sound" => sound = on,
            _ => return Err(format!("unknown option '{name}'")),
        }
    }
    // also finds wrong values
    for expected in game_options(&level, sound) {
        if !options.contains(&expected) {
            return Err(format!("the option '{}' is missing or wrong", expected.name));
        }
    }
    Ok((level, sound))
}

/// Name of a data file for the header, without the folder.
pub fn file_name(path: &[u8]) -> String {
    let name = path.rsplit(|&c| c == b'/').next().unwrap_or_default();
    String::from_utf8_lossy(name).into_owned()
}

/// Creates the file, and replaces an older one with this name.
///
/// The file is written directly: when the player quits from the menu, C++
/// ends the program, and a buffer would be lost.
fn create(path: &Path, format: DemoFormat) -> Result<Box<dyn OutboundDemoPort>, String> {
    let file = File::create(path)
        .map_err(|e| format!("Unable to create the demo {}: {e}\n", path.display()))?;
    Ok(match format {
        DemoFormat::Text => Box::new(TextDemoAdapter::new(file)),
        DemoFormat::Binary => Box::new(BinaryDemoAdapter::new(file)),
    })
}

/// Prepares recording the first level of the game.
pub fn recorder(
    path: &Path,
    format: DemoFormat,
    files: Vec<String>,
    seed: c_int,
) -> Result<Box<dyn DemoService>, String> {
    Ok(Box::new(RecordingDemoService::new(
        Box::new(BridgeGameAdapter { files, seed }),
        create(path, format)?,
    )))
}

/// A demo which is going to be played, and what is needed to start its game.
pub struct Playback {
    demo: Demo,
    level: bridge_level_t,
    bots: c_int,
    /// Whether the game must choose sounds, which takes random numbers.
    pub sound: bool,
}

impl Playback {
    /// Reads a demo in any format.
    pub fn read(path: &Path) -> Result<Self, String> {
        let error = |e: &dyn Display| format!("Unable to play the demo {}: {e}\n", path.display());
        let data = std::fs::read(path).map_err(|e| error(&e))?;
        let demo = match DemoFormat::of_file(&data) {
            DemoFormat::Text => TextDemoAdapter::new(&data[..]).read(),
            DemoFormat::Binary => BinaryDemoAdapter::new(&data[..]).read(),
        }
        .map_err(|e| error(&e))?;

        let header = &demo.header;
        let (mut level, sound) = read_game_options(&header.options).map_err(|e| error(&e))?;
        level.skill = header.skill.wrapping_sub(1);
        level.deathmatch = header.deathmatch;

        // the only games which the command line can start
        let players = (0..).zip(&header.players);
        let supported = players.into_iter().all(|(i, player)| {
            let kind = if i == 0 { PlayerKind::Human } else { PlayerKind::Bot };
            player.number == i && player.kind == kind
        });
        if header.players.is_empty() || !supported {
            return Err(error(&"the first player must be human, and all others bots"));
        }
        let bots = header.players.len() as c_int - 1;
        Ok(Self { demo, level, bots, sound })
    }

    /// Starts the game, and returns the service which plays the demo.
    pub fn start(self, files: Vec<String>) -> Box<dyn DemoService> {
        let header = &self.demo.header;
        let seed = header.seed;
        bridge::new_game_with(&self.level, header.level.as_bytes(), self.bots, seed);
        let game = || BridgeGameAdapter { files: files.clone(), seed };
        Box::new(PlaybackDemoService::new(Box::new(game()), Box::new(game()), self.demo))
    }
}
