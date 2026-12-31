//! Applies the command line to the engine's settings.

use std::ffi::c_int;

use crate::args::Args;
use crate::c_text::atoi;

/// Gameplay options.  Same layout as `gameflags_t` in cpp/src/dm_defs.h.
#[repr(C)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameFlags {
    pub nomonsters: bool,
    pub fastparm: bool,
    pub respawn: bool,
    pub res_respawn: bool,
    pub itemrespawn: bool,
    pub true3dgameplay: bool,
    pub menu_grav: c_int,
    pub more_blood: bool,
    pub jump: bool,
    pub crouch: bool,
    pub mlook: bool,
    pub autoaim: c_int,
    pub cheats: bool,
    pub have_extra: bool,
    pub limit_zoom: bool,
    pub shadows: bool,
    pub halos: bool,
    pub edge_compat: bool,
    pub kicking: bool,
    pub weapon_switch: bool,
    pub pass_missile: bool,
    pub team_damage: bool,
}

/// Settings which are still global variables in the C++ code.  Same layout
/// as `bridge_settings_t` in cpp/src/e_bridge.cc.
#[repr(C)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub flags: GameFlags,
    pub screen_width: c_int,
    pub screen_height: c_int,
    pub screen_bits: c_int,
    pub sprite_kludge: c_int,
    pub screenshot_rate: c_int,
    pub use_dlights: c_int,
    /// Values for console variables, or -1 to leave them alone.
    pub aggression: c_int,
    pub ddf_strict: c_int,
    pub ddf_lax: c_int,
    pub ddf_quiet: c_int,
    pub fullscreen: bool,
    pub rotatemap: bool,
    pub nosound: bool,
    pub nomusic: bool,
    pub nocdmusic: bool,
    /// Run exactly one game tic per frame, ignoring the clock.
    pub singletics: bool,
    pub autoquickload: bool,
}

// The C++ side checks the same sizes.
const _: () = assert!(size_of::<GameFlags>() == 32 && size_of::<Settings>() == 80);

impl Settings {
    /// Changes whatever the command line asks for.
    pub fn apply(&mut self, args: &Args) {
        let number = |option| args.value(option).map(|v| atoi(v.to_bytes()));
        let number_at = |index| args.get(index).map(|v| atoi(v.to_bytes()));

        if let Some(width) = number("-width") {
            self.screen_width = width;
        }
        if let Some(height) = number("-height") {
            self.screen_height = height;
        }
        if let Some(pos) = args.find("-res")
            && let (Some(width), Some(height)) = (number_at(pos + 1), number_at(pos + 2))
        {
            self.screen_width = width;
            self.screen_height = height;
        }
        if let Some(bits) = number("-bpp") {
            // small values are a number of bytes
            self.screen_bits = if bits <= 4 { bits.wrapping_mul(8) } else { bits };
        }
        self.screen_bits = self.screen_bits.clamp(15, 32);

        if let Some(pos) = args.find("-spritekludge") {
            self.sprite_kludge = match number_at(pos + 1).unwrap_or(self.sprite_kludge) {
                0 => 1,
                value => value,
            };
        }
        if let Some(rate) = number("-screenshot") {
            self.screenshot_rate = rate;
            self.singletics = true;
        }
        if args.has("-record-state") {
            self.singletics = true;
        }

        // The last column is the value which "-name" gives; "-noname" gives
        // the opposite.
        let flags = &mut self.flags;
        for (name, setting, value) in [
            ("windowed", &mut self.fullscreen, false),
            ("rotatemap", &mut self.rotatemap, true),
            ("sound", &mut self.nosound, false),
            ("music", &mut self.nomusic, false),
            ("cdmusic", &mut self.nocdmusic, false),
            ("singletics", &mut self.singletics, true),
            ("autoload", &mut self.autoquickload, true),
            ("itemrespawn", &mut flags.itemrespawn, true),
            ("mlook", &mut flags.mlook, true),
            ("monsters", &mut flags.nomonsters, false),
            ("fast", &mut flags.fastparm, true),
            ("extras", &mut flags.have_extra, true),
            ("shadows", &mut flags.shadows, true),
            ("halos", &mut flags.halos, true),
            ("kick", &mut flags.kicking, true),
            ("true3d", &mut flags.true3dgameplay, true),
            ("blood", &mut flags.more_blood, true),
            ("cheats", &mut flags.cheats, true),
            ("jumping", &mut flags.jump, true),
            ("crouching", &mut flags.crouch, true),
            ("weaponswitch", &mut flags.weapon_switch, true),
        ] {
            if let Some(on) = args.switch(name) {
                *setting = on == value;
            }
        }
        // takes priority over -windowed
        if let Some(on) = args.switch("fullscreen") {
            self.fullscreen = on;
        }

        if args.has("-infight") {
            self.aggression = 1;
        }
        if args.has("-dlights") {
            self.use_dlights = 1;
        } else if args.has("-nodlights") {
            self.use_dlights = 0;
        }
        if args.has("-ecompat") {
            flags.edge_compat = true;
        }
        if !flags.respawn {
            if args.has("-newnmrespawn") {
                flags.res_respawn = true;
                flags.respawn = true;
            } else if args.has("-respawn") {
                flags.respawn = true;
            }
        }

        if let Some(on) = args.switch("strict") {
            self.ddf_strict = on.into();
        }
        if let Some(on) = args.switch("lax") {
            self.ddf_lax = on.into();
        }
        if let Some(on) = args.switch("warn") {
            self.ddf_quiet = (!on).into();
        }
    }
}

/// Player speed in percent, if the `-turbo` option was given.
pub fn turbo_scale(args: &Args) -> Option<c_int> {
    let position = args.find("-turbo")?;
    let scale = args.get(position + 1).map_or(200, |v| atoi(v.to_bytes()));
    Some(scale.clamp(10, 400))
}

/// What to do once the engine has started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FirstAction {
    ShowTitle,
    LoadGame(c_int),
    NewGame {
        /// 0 is the easiest.
        skill: c_int,
        /// 0 for none, 1 for normal, 2 for the alternative rules.
        deathmatch: c_int,
        map: Vec<u8>,
        bots: c_int,
    },
}

impl FirstAction {
    pub fn from_args(args: &Args) -> Result<Self, String> {
        let number = |option| args.value(option).map(|v| atoi(v.to_bytes()));

        if ["-playdemo", "-timedemo", "-record"]
            .iter()
            .any(|option| args.has(option))
        {
            return Err("Demos are no longer supported\n".to_owned());
        }
        if let Some(slot) = number("-loadgame") {
            return Ok(Self::LoadGame(slot));
        }

        let map = args.value("-warp").map(|v| v.to_bytes().to_vec());
        let skill = number("-skill");
        if map.is_none() && skill.is_none() {
            return Ok(Self::ShowTitle);
        }

        let deathmatch = if let Some(position) = args.find("-deathmatch") {
            args.get(position + 1)
                .map_or(1, |v| atoi(v.to_bytes()).max(1))
        } else if args.has("-altdeath") {
            2
        } else {
            0
        };
        Ok(Self::NewGame {
            skill: skill.map_or(2, |skill| skill.wrapping_sub(1)),
            deathmatch,
            map: map
                .filter(|map| !map.is_empty())
                .unwrap_or_else(|| b"1".to_vec()),
            bots: number("-bots").unwrap_or(0),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::args::tests::args;

    fn start() -> Settings {
        Settings {
            screen_width: 640,
            screen_height: 480,
            screen_bits: 32,
            fullscreen: true,
            aggression: -1,
            ddf_strict: -1,
            ddf_lax: -1,
            ddf_quiet: -1,
            ..Settings::default()
        }
    }

    fn with(list: &[&str]) -> Settings {
        let mut settings = start();
        settings.apply(&args(list));
        settings
    }

    #[test]
    fn nothing_changes_without_options() {
        assert_eq!(with(&[]), start());
    }

    #[test]
    fn screen_size() {
        let s = with(&["-width", "800", "-height", "600"]);
        assert_eq!((s.screen_width, s.screen_height), (800, 600));
        let s = with(&["-width", "800", "-res", "1024", "768"]);
        assert_eq!((s.screen_width, s.screen_height), (1024, 768));
        // incomplete
        let s = with(&["-res", "1024"]);
        assert_eq!((s.screen_width, s.screen_height), (640, 480));
    }

    #[test]
    fn colour_depth() {
        for (value, bits) in [("2", 16), ("4", 32), ("1", 15), ("16", 16), ("99", 32), ("x", 15)] {
            assert_eq!(with(&["-bpp", value]).screen_bits, bits, "-bpp {value}");
        }
    }

    #[test]
    fn switches_with_negative_settings() {
        assert!(with(&["-nosound"]).nosound);
        assert!(with(&["-nomonsters"]).flags.nomonsters);
        assert!(!with(&["-sound", "-monsters"]).nosound);
        assert!(!with(&["-windowed"]).fullscreen);
        assert!(with(&["-windowed", "-fullscreen"]).fullscreen);
        assert!(!with(&["-nofullscreen"]).fullscreen);
        assert_eq!(with(&["-nowarn"]).ddf_quiet, 1);
        assert_eq!(with(&["-warn"]).ddf_quiet, 0);
    }

    #[test]
    fn respawning() {
        let flags = with(&["-respawn"]).flags;
        assert!(flags.respawn && !flags.res_respawn);
        let flags = with(&["-newnmrespawn"]).flags;
        assert!(flags.respawn && flags.res_respawn);
    }

    #[test]
    fn screenshots_use_single_tics() {
        let s = with(&["-screenshot", "35"]);
        assert_eq!((s.screenshot_rate, s.singletics), (35, true));
        assert!(!with(&["-screenshot", "35", "-nosingletics"]).singletics);
    }

    #[test]
    fn sprite_kludge() {
        assert_eq!(with(&["-spritekludge"]).sprite_kludge, 1);
        assert_eq!(with(&["-spritekludge", "3"]).sprite_kludge, 3);
        assert_eq!(with(&["-spritekludge", "-fast"]).sprite_kludge, 1);
    }

    #[test]
    fn turbo() {
        assert_eq!(turbo_scale(&args(&[])), None);
        assert_eq!(turbo_scale(&args(&["-turbo"])), Some(200));
        assert_eq!(turbo_scale(&args(&["-turbo", "150"])), Some(150));
        assert_eq!(turbo_scale(&args(&["-turbo", "9999"])), Some(400));
        assert_eq!(turbo_scale(&args(&["-turbo", "-fast"])), Some(10));
    }

    fn first(list: &[&str]) -> FirstAction {
        FirstAction::from_args(&args(list)).unwrap()
    }

    #[test]
    fn title_or_saved_game() {
        assert_eq!(first(&[]), FirstAction::ShowTitle);
        assert_eq!(first(&["-deathmatch"]), FirstAction::ShowTitle);
        assert_eq!(
            first(&["-loadgame", "3", "-warp", "E1M1"]),
            FirstAction::LoadGame(3)
        );
        assert!(FirstAction::from_args(&args(&["-playdemo", "x"])).is_err());
    }

    #[test]
    fn new_games() {
        let game = |skill, deathmatch, map: &str, bots| FirstAction::NewGame {
            skill,
            deathmatch,
            map: map.as_bytes().to_vec(),
            bots,
        };
        assert_eq!(first(&["-warp", "MAP07"]), game(2, 0, "MAP07", 0));
        assert_eq!(first(&["-skill", "5"]), game(4, 0, "1", 0));
        assert_eq!(
            first(&["-warp", "E1M1", "-bots", "3", "-deathmatch", "-fast"]),
            game(2, 1, "E1M1", 3)
        );
        assert_eq!(first(&["-warp", "1", "-deathmatch", "3"]), game(2, 3, "1", 0));
        assert_eq!(first(&["-warp", "1", "-altdeath"]), game(2, 2, "1", 0));
    }
}
