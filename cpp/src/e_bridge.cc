//----------------------------------------------------------------------------
//  EDGE Bridge between Rust and C++
//----------------------------------------------------------------------------
//
//  Copyright (c) 1999-2009  The EDGE Team.
//
//  This program is free software; you can redistribute it and/or
//  modify it under the terms of the GNU General Public License
//  as published by the Free Software Foundation; either version 2
//  of the License, or (at your option) any later version.
//
//  This program is distributed in the hope that it will be useful,
//  but WITHOUT ANY WARRANTY; without even the implied warranty of
//  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//  GNU General Public License for more details.
//
//----------------------------------------------------------------------------
//
//  Based on the DOOM source code, released by Id Software under the
//  following copyright:
//
//    Copyright (C) 1993-1996 by id Software, Inc.
//
//----------------------------------------------------------------------------
//
//  Functions called by the Rust code (declared in src/bridge.rs), and the
//  global variables from e_main.cc which other C++ files still use.  This
//  file should shrink as more of the engine moves to Rust.
//

#include "i_defs.h"

#include <time.h>

#include "ddf/switch.h"
#include "epi/path.h"

#include "am_map.h"
#include "con_gui.h"
#include "con_main.h"
#include "con_var.h"
#include "dm_defs.h"
#include "dm_state.h"
#include "dstrings.h"
#include "e_input.h"
#include "e_main.h"
#include "e_statehash.h"
#include "g_game.h"
#include "hu_stuff.h"
#include "m_argv.h"
#include "m_cheat.h"
#include "m_menu.h"
#include "m_misc.h"
#include "n_network.h"
#include "p_setup.h"
#include "p_spec.h"
#include "r_colormap.h"
#include "r_gldefs.h"
#include "r_image.h"
#include "r_local.h"
#include "r_modes.h"
#include "rad_trig.h"
#include "s_music.h"
#include "s_sound.h"
#include "sv_main.h"
#include "version.h"
#include "vm_coal.h"
#include "w_model.h"
#include "w_sprite.h"
#include "w_texture.h"
#include "w_wad.h"
#include "z_zone.h"
#include "f_interm.h"

// ---- Global variables ----

// Application active?
int app_state = APP_STATE_ACTIVE;

bool singletics = false;  // debug flag to cancel adaptiveness

FILE *logfile = NULL;
FILE *debugfile = NULL;

gameflags_t default_gameflags =
{
	false,  // nomonsters
	false,  // fastparm

	false,  // respawn
	false,  // res_respawn
	false,  // item respawn

	false,  // true 3d gameplay
	MENU_GRAV_NORMAL, // gravity
	false,  // more blood

	true,   // jump
	true,   // crouch
	true,   // mlook
	AA_ON,  // autoaim
     
	true,   // cheats
	true,   // have_extra
	false,  // limit_zoom
	false,  // shadows
	false,  // halos

	false,    // edge_compat
	true,     // kicking
	true,     // weapon_switch
	true,     // pass_missile
	false,    // team_damage
};

// -KM- 1998/12/16 These flags are the users prefs and are copied to
//   gameflags when a new level is started.
// -AJA- 2000/02/02: Removed initialisation (done in code using
//       `default_gameflags').

gameflags_t global_flags;

bool swapstereo = false;
bool mus_pause_stop = false;
bool png_scrshots = false;
bool autoquickload = false;

std::string cfgfile;
std::string iwad_base;

std::string cache_dir;
std::string ddf_dir;
std::string game_dir;
std::string home_dir;
std::string save_dir;
std::string shot_dir;

extern cvar_c m_language;
cvar_c g_aggression;
cvar_c m_goobers;

cvar_c ddf_strict;
cvar_c ddf_lax;
cvar_c ddf_quiet;

//
// SetLanguage
//
void SetLanguage(void)
{
	const char *want_lang = M_GetParm("-lang");
	if (! want_lang)
		want_lang = M_GetParm("-language");

	if (want_lang)
		m_language = want_lang;

	if (language.Select(m_language.str))
		return;

	I_Warning("Invalid language: '%s'\n", m_language.str);

	if (! language.IsValid())
		if (! language.Select(0))
			I_Error("Unable to select any language!");

	m_language = language.GetName();
}

//
// SpecialWadVerify
//
static void SpecialWadVerify(void)
{
	int lump = W_CheckNumForName("EDGEVER");
	if (lump < 0)
		I_Error("EDGEVER lump not found. Get EDGE.WAD at http://edge.sourceforge.net/");

	const void *data = W_CacheLumpNum(lump);

	// parse version number
	const char *s = (const char*)data;
	int wad_ver = atoi(s) * 100;

	while (isdigit(*s)) s++;
	s++;
	wad_ver += atoi(s);

	W_DoneWithLump(data);

	I_Printf("EDGE.WAD version %1.2f found.\n", wad_ver / 100.0);

	if (wad_ver < EDGE_WAD_VERSION)
	{
		I_Warning("EDGE.WAD is an older version (expected %1.2f)\n",
		          EDGE_WAD_VERSION / 100.0);
	}
	else if (wad_ver > EDGE_WAD_VERSION)
	{
		I_Warning("EDGE.WAD is a newer version (expected %1.2f)\n",
		          EDGE_WAD_VERSION / 100.0);
	}
}

//
// ShowNotice
//
static void ShowNotice(void)
{
	CON_MessageColor(RGB_MAKE(64,192,255));

	I_Printf("%s", language["Notice"]);
}


// ---- Interface for Rust ----

// C++ exceptions must never reach the Rust code.  Nothing is expected to
// throw one, so it is treated as a fatal error.
template <typename F> static auto Guard(F func) -> decltype(func())
{
	try
	{
		return func();
	}
	catch (...)
	{
		I_Error("Unexpected internal failure occurred!\n");
		abort();  // not reached
	}
}

// Same layout as bridge_settings_t in src/settings.rs
typedef struct
{
	gameflags_t global_flags;

	int SCREENWIDTH, SCREENHEIGHT, SCREENBITS;
	int sprite_kludge;
	int screenshot_rate;
	int use_dlights;

	// values for console variables, or -1 to leave them alone
	int g_aggression;
	int ddf_strict, ddf_lax, ddf_quiet;

	bool FULLSCREEN;
	bool rotatemap;
	bool nosound, nomusic, nocdmusic;
	bool singletics;
	bool autoquickload;
}
bridge_settings_t;

static_assert(sizeof(gameflags_t) == 32, "gameflags_t in src/settings.rs must match");
static_assert(sizeof(bridge_settings_t) == 80, "bridge_settings_t in src/settings.rs must match");

// Same layout as bridge_command_t in src/bridge.rs
typedef struct
{
	int player;
	bool is_bot;

	s16_t angleturn, mlookturn;
	s8_t forwardmove, sidemove, upwardmove;
	byte buttons, extbuttons;
}
bridge_command_t;

// Same layout as bridge_level_t in src/bridge.rs
typedef struct
{
	gameflags_t flags;

	int skill;
	int deathmatch;
	int aggression;
	int goobers;
}
bridge_level_t;

static_assert(sizeof(bridge_command_t) == 16, "bridge_command_t in src/bridge.rs must match");
static_assert(sizeof(bridge_level_t) == 48, "bridge_level_t in src/bridge.rs must match");

// defines a function which just calls an existing one
#define BRIDGE(name, call)  void name(void) { Guard([] { call; }); }

// the line types of EV_DoDonut
linetype_c donut[2];

extern "C" {

void bridge_error(const char *message)
{
	I_Error("%s", message);
	abort();  // not reached
}

void bridge_print(const char *message)
{
	Guard([=] { I_Printf("%s", message); });
}

void bridge_debug(const char *message)
{
	Guard([=] { I_Debugf("%s", message); });
}

// ---- startup and shutdown ----

void bridge_early_init(bool allow_core_dump)
{
	Guard([=]
	{
		I_SetupSignalHandlers(allow_core_dump);
		I_CheckAlreadyRunning();

		// Start the EPI Interface 
		epi::Init();

		// Start memory allocation system at the very start (SCHEDULED FOR REMOVAL)
		Z_Init();

		// -AJA- 2000/02/02: initialise global gameflags to defaults
		global_flags = default_gameflags;
	});
}

void bridge_show_version_and_exit(void)
{
	// -AJA- using I_Error here, since I_Printf crashes this early on
	I_Error("\nEDGE version is " EDGEVERSTR "\n");
	abort();  // not reached
}

void bridge_set_directories(const char *home, const char *game, const char *ddf,
	const char *cache, const char *save, const char *shot, const char *config)
{
	Guard([=]
	{
		home_dir  = home;
		game_dir  = game;
		ddf_dir   = ddf;
		cache_dir = cache;
		save_dir  = save;
		shot_dir  = shot;
		cfgfile   = config;

		SV_ClearSlot("current");
	});
}

// -AJA- 2003/11/08 The log file gets all CON_Printfs, I_Printfs,
//                  I_Warnings and I_Errors.
void bridge_open_log_files(bool want_log)
{
	Guard([=]
	{
		std::string log_fn  (epi::PATH_Join(home_dir.c_str(), EDGELOGFILE));
		std::string debug_fn(epi::PATH_Join(home_dir.c_str(), "debug.txt"));

		if (want_log)
		{
			logfile = fopen(log_fn.c_str(), "w");

			if (!logfile)
				I_Error("[E_Startup] Unable to create log file\n");
		}

		//
		// -ACB- 1998/09/06 Only used for debugging.
		//                  Moved here to setup debug file for DDF Parsing...
		//
		// -ES- 1999/08/01 Debugfiles can now be used without -DDEVELOPERS, and
		//                 then logs all the CON_Printfs, I_Printfs and I_Errors.
		//
		// -ACB- 1999/10/02 Don't print to console, since we don't have a console yet.
		//
		debugfile = fopen(debug_fn.c_str(), "w");

		if (!debugfile)
			I_Error("[E_Startup] Unable to create debugfile");
	});
}

void bridge_console_init(void)
{
	Guard([] { CON_InitConsole(); CON_ResetAllVars(); });
}

void bridge_show_banner(void)
{
	Guard([]
	{
		time_t cur_time;
		char timebuf[100];

		time(&cur_time);
		strftime(timebuf, 99, "%I:%M %p on %d/%b/%Y", localtime(&cur_time));

		I_Debugf("[Log file created at %s]\n\n", timebuf);
		I_Debugf("[Debug file created at %s]\n\n", timebuf);

		// 23-6-98 KM Changed to hex to allow versions such as 0.65a etc
		I_Printf("EDGE v" EDGEVERSTR " compiled on " __DATE__ " at " __TIME__ "\n");
		I_Printf("EDGE homepage is at http://edge.sourceforge.net/\n");
		I_Printf("EDGE is based on DOOM by id Software http://www.idsoftware.com/\n");
	});
}

BRIDGE(bridge_load_config,  M_LoadDefaults())
BRIDGE(bridge_console_args, CON_HandleProgramArgs())

void bridge_get_settings(bridge_settings_t *s)
{
	s->global_flags = global_flags;

	s->SCREENWIDTH     = SCREENWIDTH;
	s->SCREENHEIGHT    = SCREENHEIGHT;
	s->SCREENBITS      = SCREENBITS;
	s->sprite_kludge   = sprite_kludge;
	s->screenshot_rate = screenshot_rate;
	s->use_dlights     = use_dlights;

	s->g_aggression = -1;
	s->ddf_strict   = -1;
	s->ddf_lax      = -1;
	s->ddf_quiet    = -1;

	s->FULLSCREEN    = FULLSCREEN;
	s->rotatemap     = rotatemap;
	s->nosound       = nosound;
	s->nomusic       = nomusic;
	s->nocdmusic     = nocdmusic;
	s->singletics    = singletics;
	s->autoquickload = autoquickload;
}

void bridge_set_settings(const bridge_settings_t *s)
{
	Guard([=]
	{
		global_flags = s->global_flags;

		SCREENWIDTH     = s->SCREENWIDTH;
		SCREENHEIGHT    = s->SCREENHEIGHT;
		SCREENBITS      = s->SCREENBITS;
		sprite_kludge   = s->sprite_kludge;
		screenshot_rate = s->screenshot_rate;
		use_dlights     = s->use_dlights;

		if (s->g_aggression >= 0) g_aggression = s->g_aggression;
		if (s->ddf_strict >= 0) ddf_strict = s->ddf_strict;
		if (s->ddf_lax    >= 0) ddf_lax    = s->ddf_lax;
		if (s->ddf_quiet  >= 0) ddf_quiet  = s->ddf_quiet;

		strict_errors = ddf_strict.d ? true : false;
		lax_errors    = ddf_lax.d    ? true : false;
		no_warnings   = ddf_quiet.d  ? true : false;

		FULLSCREEN    = s->FULLSCREEN;
		rotatemap     = s->rotatemap;
		nosound       = s->nosound;
		nomusic       = s->nomusic;
		nocdmusic     = s->nocdmusic;
		singletics    = s->singletics;
		autoquickload = s->autoquickload;
	});
}

void bridge_system_startup(void)
{
	Guard([]
	{
		E_SystemStartup();

		// Needs to be done once the system is up and running
		I_PutTitle("EDGE v" EDGEVERSTR);
	});
}

void bridge_startup_complete(void)
{
	Guard([]
	{
		CON_MessageColor(RGB_MAKE(255,255,0));
		I_Printf("EDGE v" EDGEVERSTR " initialisation complete.\n");
	});
}

// Kill the epi interface
BRIDGE(bridge_shutdown, epi::Shutdown())

void bridge_global_progress(int step, int size, int total)
{
	Guard([=] { E_GlobalProgress(step, size, total); });
}

void bridge_node_message(const char *message)
{
	Guard([=] { E_NodeMessage(message); });
}

void bridge_node_progress(int percent)
{
	Guard([=] { E_NodeProgress(percent); });
}

void bridge_show_disk_icon(void)
{
	display_disk = true;
}

void bridge_set_iwad_base(const char *name)
{
	Guard([=] { iwad_base = name; });
}

void bridge_turbo_message(int scale)
{
	Guard([=] { CON_MessageLDF("TurboScale", scale); });
}

void bridge_set_turbo(int scale)
{
	Guard([=] { E_SetTurboScale(scale); });
}

// ---- startup steps ----

void bridge_ddf_init(void)
{
	Guard([]
	{
		I_Debugf("- Initialising DDF\n");
		DDF_Init();
	});
}

BRIDGE(bridge_rad_init,             RAD_Init())
BRIDGE(bridge_v_init_palette,       V_InitPalette())
BRIDGE(bridge_hu_init,              HU_Init())
BRIDGE(bridge_w_init_flats,         W_InitFlats())
BRIDGE(bridge_w_init_textures,      W_InitTextures())
BRIDGE(bridge_con_start,            CON_Start())
BRIDGE(bridge_verify_edge_wad,      SpecialWadVerify())
BRIDGE(bridge_m_init_con_vars,      M_InitMiscConVars())
BRIDGE(bridge_set_language,         SetLanguage())
BRIDGE(bridge_show_notice,          ShowNotice())
BRIDGE(bridge_sv_init,              SV_MainInit())
BRIDGE(bridge_w_create_user_images, W_ImageCreateUser())
BRIDGE(bridge_w_init_sprites,       W_InitSprites())
BRIDGE(bridge_w_process_tx_hi,      W_ProcessTX_HI())
BRIDGE(bridge_w_init_models,        W_InitModels())
BRIDGE(bridge_m_init,               M_Init())
BRIDGE(bridge_r_init,               R_Init())
BRIDGE(bridge_p_init,               P_Init())
BRIDGE(bridge_p_map_init,           P_MapInit())
BRIDGE(bridge_p_init_switches,      P_InitSwitchList())
BRIDGE(bridge_w_init_anims,         W_InitPicAnims())
BRIDGE(bridge_s_init,               S_Init())
BRIDGE(bridge_n_init,               N_InitNetwork())
BRIDGE(bridge_m_cheat_init,         M_CheatInit())
BRIDGE(bridge_vm_init,              VM_InitCoal())
BRIDGE(bridge_vm_load_scripts,      VM_LoadScripts())

// ---- starting a game ----

BRIDGE(bridge_start_title, E_StartTitle())

void bridge_load_game(int slot)
{
	Guard([=] { G_DeferredLoadGame(slot); });
}

// `level' has the options of a demo, or is NULL for those of the user
void bridge_new_game(int skill, int deathmatch, const char *map, int bots,
	int random_seed, const bridge_level_t *level)
{
	Guard([=]
	{
		newgame_params_c params;

		params.skill = (skill_t)skill;
		params.deathmatch = deathmatch;

		params.map = G_LookupMap(map);

		if (! params.map)
			I_Error("-warp: no such level '%s'\n", map);

		SYS_ASSERT(G_MapExists(params.map));
		SYS_ASSERT(params.map->episode);

		params.random_seed = random_seed;

		params.SinglePlayer(bots);

		if (level)
		{
			params.CopyFlags(&level->flags);

			g_aggression = level->aggression;
			m_goobers    = level->goobers;
		}

		G_DeferredNewGame(params);
	});
}

// ---- main loop ----

bool bridge_is_active(void)
{
	return (app_state & APP_STATE_ACTIVE) != 0;
}

bool bridge_quit_requested(void)
{
	return (app_state & APP_STATE_PENDING_QUIT) != 0;
}

int bridge_try_run_tics(bool *fresh)
{
	return Guard([=] { return N_TryRunTics(fresh); });
}

unsigned long long bridge_state_hash(void)
{
	return Guard([] { return E_GameStateHash(); });
}

BRIDGE(bridge_read_input,   I_ControlGetEvents())
BRIDGE(bridge_big_stuff,    G_BigStuff())
BRIDGE(bridge_display,      E_Display())
BRIDGE(bridge_con_ticker,   CON_Ticker())
BRIDGE(bridge_m_ticker,     M_Ticker())
BRIDGE(bridge_g_ticker,     G_Ticker())
BRIDGE(bridge_sound_ticker, S_SoundTicker())
BRIDGE(bridge_music_ticker, S_MusicTicker())
BRIDGE(bridge_net_update,   N_NetUpdate())

// ---- recording and playing demos ----

// returns -1 when no level is being played
int bridge_level_time(void)
{
	return (gamestate == GS_LEVEL) ? leveltime : -1;
}

// name of the current level, valid until the next level is loaded
const char *bridge_level_name(void)
{
	return currmap->name.c_str();
}

void bridge_get_level(bridge_level_t *level)
{
	level->flags      = level_flags;
	level->skill      = gameskill;
	level->deathmatch = deathmatch;
	level->aggression = g_aggression.d;
	level->goobers    = m_goobers.d;
}

// Values are those of `PendingAction' in src/demo.rs
int bridge_pending_action(void)
{
	switch (gameaction)
	{
		case ga_nothing:
			return 0;

		case ga_intermission:
			return 2;

		case ga_newgame:
		case ga_loadgame:
		case ga_endgame:
			return 3;

		default:
			return 1;
	}
}

// needs space for MAXPLAYERS commands, returns how many there are
int bridge_get_next_commands(bridge_command_t *commands)
{
	int count = 0;

	for (int pnum = 0; pnum < MAXPLAYERS; pnum++)
	{
		player_t *p = players[pnum];
		if (! p) continue;

		const ticcmd_t *cmd = N_NextTiccmd(p);
		bridge_command_t *dest = &commands[count++];

		dest->player      = pnum;
		dest->is_bot      = (p->playerflags & PFL_Bot) ? true : false;
		dest->angleturn   = cmd->angleturn;
		dest->mlookturn   = cmd->mlookturn;
		dest->forwardmove = cmd->forwardmove;
		dest->sidemove    = cmd->sidemove;
		dest->upwardmove  = cmd->upwardmove;
		dest->buttons     = cmd->buttons;
		dest->extbuttons  = cmd->extbuttons;
	}

	return count;
}

// replaces a command, does nothing if the player does not exist
void bridge_set_next_command(const bridge_command_t *command)
{
	if (command->player < 0 || command->player >= MAXPLAYERS)
		return;

	player_t *p = players[command->player];
	if (! p) return;

	ticcmd_t *cmd = N_NextTiccmd(p);

	cmd->angleturn   = command->angleturn;
	cmd->mlookturn   = command->mlookturn;
	cmd->forwardmove = command->forwardmove;
	cmd->sidemove    = command->sidemove;
	cmd->upwardmove  = command->upwardmove;
	cmd->buttons     = command->buttons;
	cmd->extbuttons  = command->extbuttons;
}

static_assert(MAXPLAYERS == 16, "MAXPLAYERS in src/bridge.rs must match");

// ---- used by the play simulation ----

int bridge_switch_count(void)
{
	return switchdefs.GetSize();
}

switchdef_c *bridge_switch(int index)
{
	return switchdefs[index];
}

bool bridge_sfx_looping(int index)
{
	return sfxdefs[index]->looping;
}

float bridge_image_height(const image_c *image)
{
	return IM_HEIGHT(image);
}

// G_ExitToHub has two versions
void bridge_exit_to_hub(int map_number, int tag)
{
	G_ExitToHub(map_number, tag);
}

void bridge_exit_to_hub_name(const char *map_name, int tag)
{
	G_ExitToHub(map_name, tag);
}

// a trigger of a script with all fields 0
rad_trigger_t *bridge_new_trigger(void)
{
	rad_trigger_t *trig = Z_New(rad_trigger_t, 1);

	Z_Clear(trig, rad_trigger_t, 1);

	return trig;
}

void bridge_delete_trigger(rad_trigger_t *trig)
{
	Z_Free(trig);
}

// an object with all fields 0
mobj_t *bridge_new_mobj(void)
{
	mobj_t *mo = Z_New(mobj_t, 1);

	Z_Clear(mo, mobj_t, 1);

	return mo;
}

void bridge_delete_mobj(mobj_t *mo)
{
	delete mo->dlight.shader;

	Z_Free(mo);
}

iteminque_t *bridge_new_iteminque(void)
{
	return Z_New(iteminque_t, 1);
}

void bridge_delete_iteminque(iteminque_t *item)
{
	Z_Free(item);
}

int bridge_thing_find_label(const mobjtype_c *info, const char *label)
{
	return DDF_StateFindLabel(info->state_grp, label, true /* quiet */);
}

// The same as bridge_weapon_state, for an object.
int bridge_thing_state(const mobjtype_c *info, int stnum)
{
	SYS_ASSERT(! info->state_grp.empty());

	if (stnum < info->state_grp.back().first)
	{
		state_t *st = &states[stnum];

		if (st->label)
		{
			int new_state = bridge_thing_find_label(info, st->label);
			if (new_state != S_NULL)
				return new_state;
		}
	}

	return stnum;
}

void bridge_add_total_kill(void)
{
	wi_stats.kills++;
}

void bridge_add_total_item(void)
{
	wi_stats.items++;
}

void bridge_add_total_secret(void)
{
	wi_stats.secret++;
}

// prepares the two line types of EV_DoDonut, the first time
void bridge_setup_donut(void)
{
	static bool donut_setup = false;

	if (donut_setup)
		return;

	donut[0].Default();
	donut[0].count = 1;
	donut[0].f.Default(movplanedef_c::DEFAULT_DonutFloor);
	donut[0].f.tex.Set("-");

	donut[1].Default();
	donut[1].count = 1;
	donut[1].f.Default(movplanedef_c::DEFAULT_DonutFloor);
	donut[1].f.dest = -32000.0f;

	donut_setup = true;
}

// The state which a weapon uses instead of this one.  If a weapon inherits states
// from another one, it can have a newer state with the same label.
int bridge_weapon_state(weapondef_c *info, int stnum)
{
	if (stnum < info->state_grp.back().first)
	{
		state_t *st = &states[stnum];

		if (st->label)
		{
			statenum_t new_state = DDF_StateFindLabel(info->state_grp, st->label, true /* quiet */);
			if (new_state != S_NULL)
				return new_state;
		}
	}

	return stnum;
}

bool bridge_weapon_sprites_exist(weapondef_c *info)
{
	return W_CheckSpritesExist(info->state_grp);
}

int bridge_zoom_fov(void)
{
	return r_zoomfov.d;
}

const mobjtype_c *bridge_mobjtype(const char *name)
{
	return mobjtypes.Lookup(name);
}

// A name of a thing in the parameter of an action, which finds it the first time.
const mobjtype_c *bridge_mobj_strref(void *ref)
{
	return ((mobj_strref_c *) ref)->GetRef();
}

int bridge_aggression(void)
{
	return g_aggression.d;
}

const mobjtype_c *bridge_mobjtype_by_number(int number)
{
	return mobjtypes.Lookup(number);
}

linetype_c *bridge_linetype(int number)
{
	return linetypes.Lookup(number);
}

sectortype_c *bridge_sectortype(int number)
{
	return sectortypes.Lookup(number);
}

const char *bridge_currmap_lump(void)
{
	return currmap->lump.c_str();
}

int bridge_currmap_music(void)
{
	return currmap->music;
}

int bridge_currmap_autotag(void)
{
	return currmap->autotag;
}

int bridge_goobers(void)
{
	return m_goobers.d;
}

sfx_t *bridge_sfx(const char *name)
{
	return sfxdefs.GetEffect(name);
}

const colourmap_c *bridge_colourmap(const char *name)
{
	return colourmaps.Lookup(name);
}

int bridge_weapondef_count(void)
{
	return weapondefs.GetSize();
}

weapondef_c *bridge_weapondef(int index)
{
	return weapondefs[index];
}

// true if monsters can not stomp players on this level
bool bridge_stomp_forced_off(void)
{
	return (currmap->force_off & MPF_Stomp) ? true : false;
}

// a player with all fields 0
player_t *bridge_new_player(void)
{
	player_t *p = new player_t;

	Z_Clear(p, player_t, 1);

	return p;
}

void bridge_delete_player(player_t *p)
{
	delete p;
}

bool bridge_language_is_valid(const char *name)
{
	return language.IsValidRef(name);
}

// the text with this name, or NULL if there is none
const char *bridge_language(const char *name)
{
	return language.IsValidRef(name) ? language[name] : NULL;
}

// ---- used when quitting ----

BRIDGE(bridge_quit_net_game,  N_QuitNetGame())
BRIDGE(bridge_stop_music,     S_StopMusic())
BRIDGE(bridge_sound_shutdown, S_Shutdown())

// stops sound, music, input and graphics, and closes the log files
BRIDGE(bridge_system_shutdown, I_SystemShutdown())

void bridge_sleep(int milliseconds)
{
	Guard([=] { I_Sleep(milliseconds); });
}

} // extern "C"

// Use these methods to set mobj entries.
// NEVER EVER modify the entries directly.
//
// Rust has the same ones in src/play/p_mobj.rs.

#define FUNCTION_BODY(field) \
{ \
	if (field) field->refcount--; \
	field = ref; \
	if (field) field->refcount++; \
}

void mobj_t::SetTarget(mobj_t *ref)  FUNCTION_BODY(target)
void mobj_t::SetSource(mobj_t *ref)  FUNCTION_BODY(source)
void mobj_t::SetTracer(mobj_t *ref)  FUNCTION_BODY(tracer)

void mobj_t::SetSupportObj(mobj_t *ref)  FUNCTION_BODY(supportobj)
void mobj_t::SetAboveMo(mobj_t *ref)     FUNCTION_BODY(above_mo)
void mobj_t::SetBelowMo(mobj_t *ref)     FUNCTION_BODY(below_mo)

#undef FUNCTION_BODY

//
// P_MobjSetRealSource
//
// -AJA- This is for missiles that spawn other missiles -- what we
//       really want to know is who spawned the original missile
//       (the "instigator" of all the mayhem :-).
//
void mobj_t::SetRealSource(mobj_t *ref)
{
	while (ref && ref->source && (ref->flags & MF_MISSILE))
		ref = ref->source;

	SetSource(ref);
}

//--- editor settings ---
// vi:ts=4:sw=4:noexpandtab
