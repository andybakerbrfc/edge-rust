//! Applies the command line to the engine's settings.

#![allow(non_camel_case_types, non_snake_case)]

use std::ffi::c_int;

use crate::args::Args;
use crate::c_text::atoi;

/// Gameplay options.  Same layout as `gameflags_t` in cpp/src/dm_defs.h.
///
/// -KM- 1998/12/16 These flags are the users prefs and are copied to
///   gameflags when a new level is started.
/// -AJA- 2000/02/02: Removed initialisation (done in code using
///       `default_gameflags').
#[repr(C)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct gameflags_t {
    /// checkparm of -nomonsters
    pub nomonsters: bool,
    /// checkparm of -fast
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
pub struct bridge_settings_t {
    pub global_flags: gameflags_t,
    pub SCREENWIDTH: c_int,
    pub SCREENHEIGHT: c_int,
    pub SCREENBITS: c_int,
    pub sprite_kludge: c_int,
    /// -ES- 2000/02/13 Takes screenshot every screenshot_rate tics.
    /// Must be used in conjunction with singletics.
    pub screenshot_rate: c_int,
    pub use_dlights: c_int,
    /// Values for console variables, or -1 to leave them alone.
    pub g_aggression: c_int,
    pub ddf_strict: c_int,
    pub ddf_lax: c_int,
    pub ddf_quiet: c_int,
    pub FULLSCREEN: bool,
    pub rotatemap: bool,
    pub nosound: bool,
    pub nomusic: bool,
    pub nocdmusic: bool,
    /// debug flag to cancel adaptiveness: runs exactly one game tic per
    /// frame, ignoring the clock
    pub singletics: bool,
    pub autoquickload: bool,
}

// The C++ side checks the same sizes.
const _: () = assert!(size_of::<gameflags_t>() == 32 && size_of::<bridge_settings_t>() == 80);

impl bridge_settings_t {
    /// Changes whatever the command line asks for.
    ///
    /// -ACB- 1999/09/20 Created. Sets Global Stuff.
    pub fn SetGlobalVars(&mut self, args: &Args) {
        let number = |option| args.M_GetParm(option).map(|v| atoi(v.to_bytes()));
        let number_at = |index| args.M_GetArgument(index).map(|v| atoi(v.to_bytes()));

        // Screen Resolution Check...
        if let Some(width) = number("-width") {
            self.SCREENWIDTH = width;
        }
        if let Some(height) = number("-height") {
            self.SCREENHEIGHT = height;
        }
        if let Some(pos) = args.M_CheckParm("-res")
            && let (Some(width), Some(height)) = (number_at(pos + 1), number_at(pos + 2))
        {
            self.SCREENWIDTH = width;
            self.SCREENHEIGHT = height;
        }
        // Bits per pixel check....
        if let Some(bits) = number("-bpp") {
            // backwards compat: small values are a number of bytes
            self.SCREENBITS = if bits <= 4 { bits.wrapping_mul(8) } else { bits };
        }
        // restrict depth to allowable values
        self.SCREENBITS = self.SCREENBITS.clamp(15, 32);

        // sprite kludge (TrueBSP)
        if let Some(pos) = args.M_CheckParm("-spritekludge") {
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

        // -AJA- 1999/10/18: Reworked these with M_CheckBooleanParm
        //
        // The last column is the value which "-name" gives; "-noname" gives
        // the opposite.
        let flags = &mut self.global_flags;
        for (name, setting, value) in [
            ("windowed", &mut self.FULLSCREEN, false),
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
            if let Some(on) = args.M_CheckBooleanParm(name) {
                *setting = on == value;
            }
        }
        // takes priority over -windowed
        if let Some(on) = args.M_CheckBooleanParm("fullscreen") {
            self.FULLSCREEN = on;
        }

        if args.has("-infight") {
            self.g_aggression = 1;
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

        // check for strict and no-warning options
        if let Some(on) = args.M_CheckBooleanParm("strict") {
            self.ddf_strict = on.into();
        }
        if let Some(on) = args.M_CheckBooleanParm("lax") {
            self.ddf_lax = on.into();
        }
        if let Some(on) = args.M_CheckBooleanParm("warn") {
            self.ddf_quiet = (!on).into();
        }
    }
}

/// Player speed in percent, if the `-turbo` option was given (part of
/// `CheckTurbo`).
pub fn turbo_scale(args: &Args) -> Option<c_int> {
    let position = args.M_CheckParm("-turbo")?;
    let scale = args.M_GetArgument(position + 1).map_or(200, |v| atoi(v.to_bytes()));
    Some(scale.clamp(10, 400))
}

/// What to do once the engine has started (part of `E_InitialState`).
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
        let number = |option| args.M_GetParm(option).map(|v| atoi(v.to_bytes()));

        // do demos and loadgames first, as they contain all of the
        // necessary state already (in the demo file / savegame).
        if ["-playdemo", "-timedemo", "-record"]
            .iter()
            .any(|option| args.has(option))
        {
            return Err("Demos are no longer supported\n".to_owned());
        }
        if let Some(slot) = number("-loadgame") {
            return Ok(Self::LoadGame(slot));
        }

        // get skill / episode / map from parms
        let map = args.M_GetParm("-warp").map(|v| v.to_bytes().to_vec());
        let skill = number("-skill");
        if map.is_none() && skill.is_none() {
            return Ok(Self::ShowTitle);
        }

        // deathmatch check...
        let deathmatch = if let Some(position) = args.M_CheckParm("-deathmatch") {
            args.M_GetArgument(position + 1)
                .map_or(1, |v| atoi(v.to_bytes()).max(1))
        } else if args.has("-altdeath") {
            2
        } else {
            0
        };
        // start the appropriate game based on parms
        Ok(Self::NewGame {
            // -KM- 1999/01/29 Use correct skill: 1 is easiest, not 0
            skill: skill.map_or(2, |skill| skill.wrapping_sub(1)),
            deathmatch,
            map: map
                .filter(|map| !map.is_empty())
                .unwrap_or_else(|| b"1".to_vec()),
            bots: number("-bots").unwrap_or(0),
        })
    }
}
