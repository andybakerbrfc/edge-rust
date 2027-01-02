# Observed bugs

Bugs of the original C++ code which were noticed during the migration to Rust.

The C++ files of the simulation (`cpp/src/p_*.cc`) which the entries mention are deleted now. They are in the history of the repository, and their Rust versions in `src/play/` have the same function names. The same applies to the parser for scripts, `cpp/src/rad_pars.cc`, which `crates/edge-rts` replaces, and to most of `rad_trig.cc` and `rad_act.cc`.

The bugs are **kept for now**, so that the Rust code can be compared with the C++ code. Where the Rust code already differs, the entry says so. They are reviewed after the migration. Add new entries at the end, with the same headings.

| | Bug | Affects | Status |
|---|---|---|---|
| 1 | [`PNAMES` of the main WAD is not used](#1-pnames-of-the-main-wad-is-not-used) | Wall textures of some add-on WADs | Kept, for review |
| 2 | [Long messages overflow a buffer](#2-long-messages-overflow-a-buffer) | Console messages over 1,023 bytes | Kept in C++, avoided in Rust |
| 3 | [Lump names with nine letters are accepted](#3-lump-names-with-nine-letters-are-accepted) | Mistakes in DDF files | Kept, without writing behind the buffer |
| 4 | [`PLAYPAL` is loaded twice](#4-playpal-is-loaded-twice) | Nothing, but the lump was never released | Fixed |
| 5 | [The order of lumps with the same name is not defined](#5-the-order-of-lumps-with-the-same-name-is-not-defined) | WADs with duplicate lumps | Fixed: the last one is used |
| 6 | [`#VERSION` in DDF files is calculated wrongly](#6-version-in-ddf-files-is-calculated-wrongly) | DDF files with some version numbers | Kept |
| 7 | [A backslash makes a DDF `#DEFINE` swallow the rest of the file](#7-a-backslash-makes-a-ddf-define-swallow-the-rest-of-the-file) | DDF files with such a `#DEFINE` | Kept |
| 8 | [An RTS `#DEFINE` cannot be changed or forgotten](#8-an-rts-define-cannot-be-changed-or-forgotten) | Add-ons with several RTS scripts | Kept |
| 9 | [`DAMAGE_MONSTERS` with a tag gives a warning](#9-damage_monsters-with-a-tag-gives-a-warning) | RTS scripts, mostly in strict mode | Kept |
| 10 | [Hyphens in the names of DDF entries are ignored](#10-hyphens-in-the-names-of-ddf-entries-are-ignored) | Replaced textures of TNT and Plutonia | Kept |
| 11 | [The last name in Boom's `ANIMATED` lump is not cut off](#11-the-last-name-in-booms-animated-lump-is-not-cut-off) | Damaged lumps | Kept |
| 12 | [Sounds with long names are mixed up](#12-sounds-with-long-names-are-mixed-up) | Add-ons with such sounds | Kept |
| 13 | [Levels cannot be extended or used as a template](#13-levels-cannot-be-extended-or-used-as-a-template) | Add-ons with such levels | Kept |
| 14 | [Things share the benefits of their template](#14-things-share-the-benefits-of-their-template) | DDF files with templates and benefits | Kept |
| 15 | [A pickup message after a template destroys the message of the template](#15-a-pickup-message-after-a-template-destroys-the-message-of-the-template) | DDF files with such things | Not in Rust |
| 16 | [An unknown reference point reads past the end of a table](#16-an-unknown-reference-point-reads-past-the-end-of-a-table) | Mistakes in `SECTORS.DDF` and `LINES.DDF` | Not in Rust |
| 17 | [The pickup effect of a powerup belongs to another powerup](#17-the-pickup-effect-of-a-powerup-belongs-to-another-powerup) | Nothing yet, the effect is not implemented | Kept |
| 18 | [Berserk in an RTS script changes a thing](#18-berserk-in-an-rts-script-changes-a-thing) | RTS scripts with `POWERUP_BERSERK` | Not in Rust |
| 19 | [A level with an unknown episode gives no warning](#19-a-level-with-an-unknown-episode-gives-no-warning) | Mistakes in `LEVELS.DDF` | Fixed, review later |
| 20 | [More languages than texts end the program](#20-more-languages-than-texts-end-the-program) | Very small `LANGUAGE.LDF` files | Not in Rust |
| 21 | [The message for a bad `PATH_EVENT` reads a missing parameter](#21-the-message-for-a-bad-path_event-reads-a-missing-parameter) | Mistakes in RTS scripts | Not in Rust |
| 22 | [A respawned monster fades away again](#22-a-respawned-monster-fades-away-again) | Monsters which fade when they die | Kept |
| 23 | [A muzzle flash stops the movement of a weapon model](#23-a-muzzle-flash-stops-the-movement-of-a-weapon-model) | Add-ons with 3D models for weapons | Kept |
| 24 | [An extrafloor can be put inside the highest one](#24-an-extrafloor-can-be-put-inside-the-highest-one) | Mistakes in levels | Kept |
| 25 | [The key of an upgraded weapon stays lit](#25-the-key-of-an-upgraded-weapon-stays-lit) | Add-ons with weapon upgrades | Kept |
| 26 | [`ZOOM_FOV` of a weapon has the wrong unit](#26-zoom_fov-of-a-weapon-has-the-wrong-unit) | Add-ons with such weapons | Kept |
| 27 | [A ceiling can move into an extrafloor](#27-a-ceiling-can-move-into-an-extrafloor) | Levels with both | Kept |
| 28 | [A mark on the automap can be invisible](#28-a-mark-on-the-automap-can-be-invisible) | Marks at one place | Kept |
| 29 | [The option for more blood can break the playback of a game](#29-the-option-for-more-blood-can-break-the-playback-of-a-game) | Demos and network games with this option | Kept |
| 30 | [A level which is in a WAD twice is built twice](#30-a-level-which-is-in-a-wad-twice-is-built-twice) | WADs with such levels | Kept |
| 31 | [The vector `'0 0 0'` in a COAL script can have another value](#31-the-vector-0-0-0-in-a-coal-script-can-have-another-value) | `math.normalize`, and add-ons with own scripts | Kept |
| 32 | [A text in a COAL script can be mistaken for a symbol](#32-a-text-in-a-coal-script-can-be-mistaken-for-a-symbol) | COAL scripts with texts such as `")"` | Kept |
| 33 | [Parameters of a COAL function get the wrong names](#33-parameters-of-a-coal-function-get-the-wrong-names) | Functions with a function as parameter | Kept |
| 34 | [A COAL error leaves values on the stack](#34-a-coal-error-leaves-values-on-the-stack) | Nothing yet, EDGE ends after such an error | Kept |
| 35 | [COAL accepts calls without parameters](#35-coal-accepts-calls-without-parameters) | Mistakes in COAL scripts | Kept |
| 36 | [Mistakes in COAL scripts can crash the program](#36-mistakes-in-coal-scripts-can-crash-the-program) | Mistakes in COAL scripts | Not in Rust |
| 37 | [Closing the window can crash the program](#37-closing-the-window-can-crash-the-program) | Closing the window with sound on | Fixed, review the exit sound |
| 38 | [A bot without a weapon can crash the program](#38-a-bot-without-a-weapon-can-crash-the-program) | Games with bots, seen on TNT MAP30 | Kept. TNT MAP30 is ignored for the moment |
| 39 | [Loading TNT MAP31 twice changes its checksum](#39-loading-tnt-map31-twice-changes-its-checksum) | Savegames on this level | Fixed for now. To be replaced by a script after the migration. TNT MAP31 is not tested until then |
| 40 | [The warning about a missing patch uses released memory](#40-the-warning-about-a-missing-patch-uses-released-memory) | Add-ons with such textures | Fixed, accepted |
| 41 | [A donut without a neighbour crashes the program](#41-a-donut-without-a-neighbour-crashes-the-program) | Mistakes in levels and scripts | Kept |
| 42 | [Two glowing things in a sector can stop the game](#42-two-glowing-things-in-a-sector-can-stop-the-game) | Levels with two things that make a floor, ceiling or wall glow | Kept |
| 43 | [Bots never follow a player](#43-bots-never-follow-a-player) | Cooperative games with bots | Kept |
| 44 | [A bot reads in front of its ammunition](#44-a-bot-reads-in-front-of-its-ammunition) | Bots which change their weapon | Kept |
| 45 | [Monsters without a direction read behind a table](#45-monsters-without-a-direction-read-behind-a-table) | Monsters without a target, such as those which wander | Fixed |
| 46 | [The seventh shot of a spreader reads behind a table](#46-the-seventh-shot-of-a-spreader-reads-behind-a-table) | DDF files with a `SPREADER` attack without `RESET_SPREADER` | Kept, for review |
| 47 | [Infighting searches at a wrong place](#47-infighting-searches-at-a-wrong-place) | The option `-infight` | Kept |
| 48 | [`MLOOK_TURN` does not turn](#48-mlook_turn-does-not-turn) | DDF files with this action | Kept |
| 49 | [Missiles check their own invulnerability](#49-missiles-check-their-own-invulnerability) | Things which are invulnerable, and missiles with this flag | Kept |
| 50 | [Lines of Hexen levels have the wrong type](#50-lines-of-hexen-levels-have-the-wrong-type) | Levels in the format of Hexen | Kept |
| 51 | [A missile without an attack can crash the program](#51-a-missile-without-an-attack-can-crash-the-program) | DDF files with a weakness and missiles made by `SPAWN` | Kept |
| 52 | [A closed pipe can stop the program from ending](#52-a-closed-pipe-can-stop-the-program-from-ending) | Messages sent to another program, such as `head` | Kept |

## 1. `PNAMES` of the main WAD is not used

**What happens.** An add-on WAD with `TEXTURE1` or `TEXTURE2` but without `PNAMES` should use an earlier `PNAMES`. The engine never looks in the main WAD, so it ignores the textures of the add-on, without a message.

**Background.** `PNAMES` ("patch names") is a numbered list of the wall patches, the pictures that wall textures are built from. It holds only names, not the pictures:

| Bytes | Contents |
|---|---|
| 4 | Number of names |
| 8 each | Lump name of a patch, such as `WALL00_3` |

`TEXTURE1` and `TEXTURE2` define the wall textures. Each texture has a name, a size and a list of patches with their positions. A patch is given as a number, which is its position in `PNAMES`:

```text
TEXTURE1:  a texture, 128 x 128:  patch 15 at (0, 0),  patch 22 at (64, 0)
                                        |
PNAMES:    entry 15 = "WALL00_3"  <-----+
                                        |
           lump WALL00_3 = the picture <+
```

(The numbers are only an example.)

Without `PNAMES`, the numbers in `TEXTURE1` mean nothing. An add-on that uses only the patches of the original game can reasonably leave it out and rely on the list of the main WAD.

**Cause.** `W_GetTextureLumps` in `cpp/src/w_wad.cc` searches backwards through the loaded files, but stops before file 0, which is the main WAD:

```cpp
// find an earlier PNAMES lump when missing.
// Ditto for palette.
...
for (cur=file; res->pnames == -1 && cur > 0; cur--)
	res->pnames = data_files[cur]->wadtex.pnames;
```

`W_InitTextures` in `cpp/src/w_texture.cc` then skips every file without `PNAMES`. The comment shows that the search was meant to work.

The search for a missing palette has the same limit. That has no effect: the only code which uses this palette is `V_InitPalette`, and it takes the first one it finds.

**In Rust.** `texture_lumps` in `crates/edge-lump` does the same on purpose. The test `missing_patch_names_are_taken_from_an_earlier_add_on` records it.

**Possible fix.** Include file 0 in the search (`cur >= 0`), and in Rust remove `skip(1)` and change the test.

**Effect of the fix.** The textures of such add-ons would appear. Add-ons with their own `PNAMES` would not change. Most add-ons with new textures probably have one, because adding a patch requires it, so few WADs should be affected.

## 2. Long messages overflow a buffer

**What happens.** A long console message overwrites other memory, which can end the program. A command-line argument of 6,000 bytes did this, because the arguments are printed at startup.

**Cause.** The functions format the message with `vsprintf`, which does not check the size of the buffer:

| Function | File | Buffer in bytes |
|---|---|---:|
| `CON_Printf`, `CON_Message`, `CON_MessageLDF` | `cpp/src/con_con.cc` | 1,024 |
| `I_Printf` | `cpp/src/unx_system.cc` | 2,048 |
| `I_Warning`, `I_Error` | `cpp/src/unx_system.cc` | 4,096 |
| `I_Debugf`, `I_Logf` | `cpp/src/m_misc.cc` | 4,096 |

`I_Debugf` and `I_Logf` check the last byte of the buffer, but only after it may have been overwritten. `I_Printf` also turns each newline into two characters, in the same buffer.

**In Rust.** `src/logger.rs` splits long messages into pieces of up to 1,000 bytes, so messages from Rust are safe. Messages from C++ code are not.

**Possible fix.** Use `vsnprintf` with the size of the buffer, which cuts off long messages. The problem disappears when these functions are ported.

## 3. Lump names with nine letters are accepted

**What happens.** A lump name can have eight letters. A name with nine is not refused: its first eight letters are used, and one byte is written behind the end of a buffer.

**Cause.** `W_CheckNumForName2` and `W_CheckNumForName_GFX` in `cpp/src/w_wad.cc` compare with the wrong limit:

```cpp
char buf[9];

for (i = 0; name[i]; i++)
{
	if (i > 8)      // should be i >= 8
	{
		I_Warning("W_CheckNumForName: Name '%s' longer than 8 chars!\n", name);
		return -1;
	}
	buf[i] = toupper(name[i]);
}
buf[i] = 0;         // buf[9] for a name with nine letters
```

`W_CheckNumForTexPatch` checks the length only if `DEVELOPERS` is defined. Its only caller uses names from `PNAMES`, which cannot be longer than eight letters.

Such names can come from DDF files: `DDF_MainGetLumpName` gives only a warning for nine letters, and an error for more.

**In Rust.** `LumpName::new` in `crates/edge-lump` refuses names over eight letters. `src/w_wad.rs`, which C++ uses, still ignores the ninth one, so that such DDF files keep working. Nothing is written behind a buffer.

**Possible fix.** Compare with `i >= 8`. To keep such DDF files working, cut the name to eight letters where the DDF file is read.

## 4. `PLAYPAL` is loaded twice

**What happens.** The palette is loaded twice from the lump cache, but released only once. The cache therefore considers the first one in use until the program ends.

Both are the same lump, unless an add-on WAD has a `PLAYPAL` too: the first call then finds the one of the add-on, and the second uses the one of the main WAD.

This has no effect today, because the cache never frees anything. It would keep 11 kB in memory once the cache does.

**Cause.** `V_InitPalette` in `cpp/src/r_colormap.cc` loads the lump by name, and replaces the pointer without using it:

```cpp
const byte *pal = (const byte*)W_CacheLumpName("PLAYPAL");
...
pal = (const byte*)W_CacheLumpNum(pal_lump);
...
W_DoneWithLump(pal);
```

The first call is not completely useless: it ends the program if there is no `PLAYPAL`. The check for `pal_lump == -1` does the same.

**Fixed** on 2027-01-01: the first call is removed.

## 5. The order of lumps with the same name is not defined

**What happens.** When one WAD has several lumps with the same name and kind, it is not defined which one is used. It can change when other WADs are loaded.

**Cause.** `SortLumps` in `cpp/src/w_wad.cc` sorts by name, file and kind. Lumps for which all three are equal end up in any order, because the `QSORT` macro is not a stable sort. `SortSpriteLumps` has the same problem with sprites.

In the main WADs of Doom, Doom II, TNT and Plutonia and in the Master Levels, such lumps have the same contents. The exceptions are the parts of maps, such as `THINGS`, which are never found by name.

**In Rust.** `edge-lump` always uses the last one in the WAD. This was decided on 2026-12-31. For sprites, the last one is listed first, because `InstallSpriteLump` uses the first one it gets. A level which appears twice is different: the first one counts, as in C++.

The engine uses `edge-lump` since 2027-01-01, so the C++ code no longer exists.

## 6. `#VERSION` in DDF files is calculated wrongly

**What happens.** A DDF file can say which version of EDGE it needs. Some old versions are refused, and some newer ones are accepted:

| In the file | Calculated | Result in EDGE 1.35 |
|---|---:|---|
| `#VERSION 1.27` | 119 | Refused as illegal, but should be accepted |
| `#VERSION 1.29` | 125 | Accepted |
| `#VERSION 1.35` | 127 | Accepted |
| `#VERSION 1.39` | 127 | Accepted, but should be refused as too new |

**Cause.** `DDF_ParseVersion` in `cpp/ddf/main.cc` combines the digits with `|` instead of `+`:

```cpp
int ddf_version = ((str[0] - '0') * 100) |
                  ((str[2] - '0') *  10) |
			       (str[3] - '0');
```

The message for an illegal number has a second mistake: it prints the rest of the file, not only the number. In a long file, this overflows the buffer of 2,048 bytes in `DDF_Error`.

**In Rust.** `crates/edge-ddf` calculates the same numbers on purpose. The test `versions_are_checked_like_in_the_cpp_code` records it. The message contains only the line. RTS scripts have their own check, which is correct.

**Possible fix.** Use `+`.

**Effect of the fix.** Files for 1.23 to 1.27 would load. Files for 1.36 to 1.39 would be refused.

## 7. A backslash makes a DDF `#DEFINE` swallow the rest of the file

**What happens.** A backslash at the end of a line should continue a `#DEFINE` on the next line. Instead, the value contains everything up to the end of the file. All definitions after it are missing, without a message.

**Cause.** `DDF_MainReadFile` in `cpp/ddf/main.cc` remembers that it has seen a backslash, but never forgets it at the end of the line:

```cpp
if (*memfileptr == '\\')
	line = true;
if (*memfileptr == '\n' && !line)
	break;
```

A backslash in the middle of the line has the same effect.

**In Rust.** `crates/edge-ddf` does the same on purpose. The test `after_a_backslash_a_define_never_ends` records it.

**Possible fix.** Set `line` to false after each line end. The backslash and the line end should then be removed from the value as well.

## 8. An RTS `#DEFINE` cannot be changed or forgotten

**What happens.**

- A second `#DEFINE` for the same name has no effect. The first value stays, without a message.
- The names stay defined for all RTS scripts which are loaded later. A name in one add-on can change the script of another one.

DDF files behave differently: a second `#DEFINE` is an error, and all names are forgotten at the end of the file.

**Cause.** `RAD_CollectParameters` in `cpp/src/rad_pars.cc` replaces names in every line, also in the `#DEFINE` itself. After `#DEFINE A 1`, the line `#DEFINE A 2` therefore defines the name `1`. The list `defines` is never cleared.

**In Rust.** `crates/edge-rts` does the same on purpose. The tests `changing_a_define_has_no_effect` and `defines_are_kept_for_later_files` record it.

**Possible fix.** Do not replace the name in a `#DEFINE`, and clear the list at the start of each script.

**Effect of the fix.** An add-on which uses the names of another script on purpose would stop working.

## 9. `DAMAGE_MONSTERS` with a tag gives a warning

**What happens.** `DAMAGE_MONSTERS IMP 50 TAG=5` damages only monsters with this tag, as intended. But it also gives the warning "Too many parameters". In strict mode, this is an error, so the tag cannot be used.

**Cause.** The table `radtrig_parsers` in `cpp/src/rad_pars.cc` allows only two parameters, although `RAD_ParseDamageMonsters` handles a third one:

```cpp
{2, "DAMAGE_MONSTERS", 3,3, RAD_ParseDamageMonsters},     // should be 3,4
{2, "THING_EVENT", 3,4, RAD_ParseThingEvent},             // correct
```

The numbers include the command itself.

**In Rust.** `crates/edge-rts` has the same table.

**Possible fix.** Change the limit to 4.

## 10. Hyphens in the names of DDF entries are ignored

**What happens.** The name of an entry can only contain letters, digits, `_`, `:` and `+`. Other characters are ignored without a message. `[tex:a-brick1]` therefore defines the texture `ABRICK1` instead of `A-BRICK1`.

This affects 48 entries in `data/base_dhtp.ddf`, which replace textures with better ones. TNT and Plutonia have textures with such names, such as `METAL-BD` and `A-BRICK1`. These cannot be replaced.

This was found by reading the code and comparing the names, not by looking at the textures in the game.

**Cause.** The state `reading_newdef` in `DDF_MainProcessChar` in `cpp/ddf/main.cc`:

```cpp
else if ((isalnum(character)) || (character == '_') ||
		 (character == ':')   || (character == '+'))
```

**In Rust.** `crates/edge-ddf` ignores the same characters. The test `other_characters_in_names_are_ignored` records it.

**Possible fix.** Allow `-` in names, and give a warning for other characters.

**Effect of the fix.** These textures would be replaced. Entries in add-ons whose names contain a hyphen would get another name, so references to them without the hyphen would stop working.

## 11. The last name in Boom's `ANIMATED` lump is not cut off

**What happens.** Each record of the lump has two names with space for nine bytes: eight characters and a zero. If the ninth byte of the last name is not zero, it becomes part of the name. The first name is cut off after eight characters as intended.

Correct lumps always have the zero, so this only affects damaged ones. Such an animation has a last name which no lump can have.

**Cause.** `DDF_ParseANIMATED` in `cpp/ddf/anim.cc` has the two variables swapped. `last[8]` is set to zero before `last` is filled:

```cpp
// make sure names are NUL-terminated
memcpy(first, data+10, 9);  last[8] = 0;
memcpy( last, data+ 1, 9); first[8] = 0;
```

`last` then has no zero at the end, so the debug message below it can also read past the end of the variable. `DDF_ParseSWITCHES` does this correctly.

**In Rust.** `crates/edge-boom` returns the same names on purpose, without reading too far. The test `only_the_last_name_of_an_animation_can_have_nine_characters` records it.

**Possible fix.** Cut both names off after eight characters.

**Effect of the fix.** None for correct lumps.

## 12. Sounds with long names are mixed up

**What happens.** A sound can have a name of any length, but only the first eight characters count when something uses it. If an add-on defines `LONGNAME1` and `LONGNAME2`, a switch with `ON_SOUND=LONGNAME1` plays one of the two at random.

The names are also compared in another way than elsewhere in DDF, where underscores make no difference. `[MY_SOUND]` and `[MYSOUND]` are the same entry, but `ON_SOUND=MYSOUND` does not find a sound which was defined as `MY_SOUND`. This gives the warning "Unknown SFX".

The standard sounds are not affected.

**Cause.** `sfxdef_container_c::GetEffect` in `cpp/ddf/sfx.cc` compares with a fixed limit, and does not use `DDF_CompareName`. Several matches are intended for wildcards such as `POSIT?`, so it gives no warning:

```cpp
if (strncasecmpwild(name, si->name.c_str(), 8) == 0)
```

**In Rust.** `Sound::find_all` in `crates/edge-core` does the same on purpose. The tests `only_eight_characters_count` and `underscores_count` record it.

**Possible fix.** Compare whole names, and ignore underscores.

**Effect of the fix.** Add-ons which use a long name cut off after eight characters would lose the sound.

## 13. Levels cannot be extended or used as a template

**What happens.** `[++MAP01]` and `TEMPLATE=MAP01;` in `LEVELS.DDF` always end the program, with "Unknown level to extend" or "Unknown level template". Both work for all other kinds of definitions.

If a level is defined twice, the list contains both. This does no harm, because the last one is found.

**Cause.** `mapdef_container_c::Lookup` in `cpp/ddf/level.cc` ignores levels without an episode. But `DDF_LevelCleanUp` sets the episodes only after all files were read, so no level is found before that:

```cpp
// ignore maps with unknown episode_name
if (! m->episode)
	continue;
```

**In Rust.** `crates/edge-ddf` does the same on purpose. The test `earlier_levels_are_never_found` records it.

**Possible fix.** Look for the level without this check while reading the files.

**Effect of the fix.** None for existing files, as those which use it do not work.

## 14. Things share the benefits of their template

**What happens.** If a thing uses another one as a `TEMPLATE` and then adds a benefit or a pickup effect, the template and all other things made from it get it too.

An empty list is not affected.

**Cause.** `mobjtype_c::CopyDetail` in `cpp/ddf/thing.cc` copies the pointer to the first element of each linked list, not the list:

```cpp
pickup_benefits = src.pickup_benefits;
```

**In Rust.** `crates/edge-ddf` does the same on purpose, with `SharedList` in `crates/edge-core`. The test `a_template_shares_its_lists` records it.

**Possible fix.** Copy the elements. In Rust, replace `SharedList` by `Vec`.

**Effect of the fix.** The templates would keep their own benefits. Add-ons may have been balanced with the wrong ones.

## 15. A pickup message after a template destroys the message of the template

**What happens.** If a thing uses a `TEMPLATE` with a `PICKUP_MESSAGE`, and then sets its own, the message of the template is deleted from memory. What the template shows afterwards is undefined.

**Cause.** `pickup_message` is only a pointer, which `CopyDetail` copies. `DDF_MainGetString` treats it as a `epi::strent_c`, which deletes the old text before it stores the new one.

**In Rust.** Each thing has its own text.

**Possible fix.** Make `pickup_message` a `epi::strent_c`.

## 16. An unknown reference point reads past the end of a table

**What happens.** An unknown word for a height, such as `DEST_REF=FLOR;`, should give the warning "Unknown Reference Point". Instead, the program continues to read behind the table and can crash.

**Cause.** `reference_types` in `cpp/ddf/sector.cc` has no last entry `{NULL, 0, 0}`, unlike all similar tables.

**In Rust.** `crates/edge-ddf` gives the warning.

**Possible fix.** Add the last entry.

## 17. The pickup effect of a powerup belongs to another powerup

**What happens.** `PICKUP_EFFECT = "POWERUP_ACIDSUIT(1)"` creates an effect for the automap. From the third name on, each effect belongs to the next powerup. The last one, `POWERUP_SCUBA`, belongs to a powerup which does not exist.

This cannot be seen, because the game ignores these effects (`FIXME` in `cpp/src/p_inter.cc`).

**Cause.** `DDF_MobjGetPickupEffect` in `cpp/ddf/thing.cc` passes the position in the table `powertype_names` instead of the powerup. The table has two names for Berserk, so the numbers differ:

```cpp
BA_ParsePowerupEffect(fx_list, num_vals, p, temp.amount, parambuf);
```

The number of parameters is not checked either. If one is missing, the effect contains a random number.

**In Rust.** `crates/edge-ddf` has the same wrong powerups. The test `the_effect_of_a_powerup_is_for_another_one` records it. A missing number is 0.

**Possible fix.** Pass `powertype_names[p].flags`.

## 18. Berserk in an RTS script changes a thing

**What happens.** `GIVE_BENEFIT POWERUP_BERSERK(60)` in an RTS script gives the powerup to the players, but does not switch to the fist. Instead, the last thing of `THINGS.DDF` gets two more pickup effects: whoever picks it up switches to the fist.

**Cause.** `DDF_MobjGetBenefit` in `cpp/ddf/thing.cc` is also used for RTS scripts, but adds the effects to the thing which is being read, `dynamic_mobj`. This still points to the last thing.

**In Rust.** `crates/edge-rts` cannot change definitions, so it only returns the benefit.

**Possible fix.** Return the effects with the benefit, and use them in the script.

## 19. A level with an unknown episode gives no warning

**What happens.** A level with an unknown `EPISODE` cannot be found in the game, and nothing says why.

**Cause.** `DDF_LevelCleanUp` in `cpp/ddf/level.cc` has a warning for this, but checks the name instead of the result. The name is never missing:

```cpp
m->episode = gamedefs.Lookup(m->episode_name.c_str());

if (! m->episode_name)      // should be m->episode
```

**In Rust.** Levels contain the name of their episode. `CheckingDefCompletionService` in `edge-ddf` shows the warning.

**Possible fix.** Check `m->episode`.

## 20. More languages than texts end the program

**What happens.** If the language files define more languages than texts, the program writes behind the end of an array and can crash. The standard file has hundreds of texts, so this only affects tests.

**Cause.** `LoadLanguageReferences` in `cpp/ddf/language.cc` creates one list for each text, but there is one for each language:

```cpp
values = new epi::strbox_c[refs.GetSize()];     // should be choices.GetSize()
```

**In Rust.** `crates/edge-ddf` has one list for each language.

**Possible fix.** As in the comment above.

## 21. The message for a bad `PATH_EVENT` reads a missing parameter

**What happens.** `PATH_EVENT :5` has no label, which is an error. The message can contain anything, or the program crashes before it is shown.

**Cause.** `RAD_ParsePathEvent` in `cpp/src/rad_pars.cc` prints `pars[2]`, but the command has only `pars[1]`.

**In Rust.** The message of `crates/edge-rts` contains the label.

**Possible fix.** Use `pars[1]`.

## 22. A respawned monster fades away again

**What happens.** If monsters respawn where they died, a monster which became invisible when it died appears, and then slowly fades away again. It stays invisible while it fights.

This was found by reading the code, not by playing.

**Cause.** `ResurrectRespawn` in `cpp/src/p_mobj.cc` sets the current visibility, but not the one it approaches in each tic (`vis_target`). `P_BringCorpseToLife` in `cpp/src/p_action.cc`, which the Arch-vile uses, does the opposite, which is correct: the monster appears slowly.

**In Rust.** `src/play/p_mobj.rs` and `src/play/p_action.rs` do the same.

**Possible fix.** Also set `vis_target`.

## 23. A muzzle flash stops the movement of a weapon model

**What happens.** A 3D model of a weapon moves smoothly from one frame to the next. When the muzzle flash appears or changes, the weapon jumps to its new frame at once.

This and the following bugs were found by reading the code, not by playing.

**Cause.** The weapon and its flash are separate sprites, but `P_SetPsprite` in `cpp/src/p_weapon.cc` uses one `weapon_last_frame` for both. The flash resets it.

**In Rust.** `Rplayer` in `crates/edge-renderer` also has one value for both (`last_weapon_state`).

**Possible fix.** One value for each sprite.

## 24. An extrafloor can be put inside the highest one

**What happens.** An extrafloor which overlaps another one is an error. If it overlaps only the highest one, there is no message, and the level starts with both.

**Cause.** The loop in `P_ExtraFloorFits` in `cpp/src/p_maputl.cc` ends before the last extrafloor:

```cpp
for (ef=sec->bottom_ef; ef && ef->higher; ef=ef->higher)    // should be only "ef"
```

**In Rust.** `src/play/p_maputl.rs`, which the engine uses, and `SectorStore::extra_floor_fits` in `crates/edge-playsim` do the same.

**Possible fix.** Check all of them. Levels which work today could then end with an error, so a warning may be better.

## 25. The key of an upgraded weapon stays lit

**What happens.** A new weapon can replace an older one (`UPGRADES`). If they are on different number keys, the status bar still shows the key of the old weapon as available, until the player gets or loses another weapon.

**Cause.** `P_AddWeapon` in `cpp/src/p_user.cc` calls `P_UpdateAvailWeapons` before it takes the old weapon away.

**In Rust.** `src/play/p_user.rs` does the same. `Player` in `crates/edge-playsim` keeps the lit keys as a separate value, so that it can do the same.

**Possible fix.** Call `P_UpdateAvailWeapons` at the end.

## 26. `ZOOM_FOV` of a weapon has the wrong unit

**What happens.** A weapon with its own `ZOOM_FOV` shows a wrong view when zooming, and does not zoom at all with 180 degrees or more. The zoom of other weapons is right, because it comes from the setting `r_zoomfov`.

**Cause.** The DDF parser stores an angle, where a full turn is 2^32 (`DDF_MainGetAngle`). The player has an `int`, and `cpp/src/r_render.cc` expects degrees. 10 degrees become 119,304,647.

**In Rust.** The definition has an `Angle`. `zoom_fov` of the player is a plain number, as in C++.

**Possible fix.** Convert the angle to degrees when the player zooms.

## 27. A ceiling can move into an extrafloor

**What happens.** A ceiling which moves down should stop at the highest extrafloor below it. It moves on into the extrafloor.

**Cause.** `P_CheckSolidSectorMove` in `cpp/src/p_map.cc` has a wrong sign. `dh` is negative when moving down, so this looks at a place above the ceiling:

```cpp
(sec->c_h - dh < sec->top_ef->top_h)    // should be c_h + dh
```

**In Rust.** `src/play/p_map.rs` does the same.

**Possible fix.** Use `+`. Levels may depend on the current behaviour.

## 28. A mark on the automap can be invisible

**What happens.** A mark which the player sets on the automap is not shown if its x coordinate is exactly -777. The message still says that it was set.

**Cause.** `cpp/src/am_map.cc` uses this x coordinate for "no mark" (`NO_MARK_X`).

**In Rust.** `AutomapView::marks` in `crates/edge-automap` leaves out such a mark too.

**Possible fix.** Remove the comparison. The Rust code already has an `Option` for marks which are not set.

## 29. The option for more blood can break the playback of a game

**What happens.** With the option "Blood" on, the same input can lead to another course of the game. Monsters then decide differently, for example.

**Cause.** `P_SpawnBlood` in `cpp/src/p_mobj.cc` chooses the number of drops with `M_Random`, but each drop takes numbers from `P_Random`. `M_Random` is not for anything that influences the game: sounds and menus use it too, and only the state of `P_Random` is set at the start of a game (`random_seed`). So another number of drops shifts all later results of `P_Random`.

With the option off there is always one drop, and this cannot happen.

**In Rust.** `src/play/p_mobj.rs` does the same.

**Possible fix.** Choose the number of drops with `P_Random`. This changes the course of games with this option.

## 30. A level which is in a WAD twice is built twice

**What happens.** If a WAD has two levels with the same name, the log says that the second one is skipped. It is built and written to the GWA file all the same. A lump of another kind with the name of a level, such as `MAP01`, is taken for a level as well. This only gives a warning about missing vertices.

**Cause.** `DetermineLevelNames` in glBSP (`wad.c`) writes the message, but the next step compares each lump only with the list of names.

**In Rust.** `crates/edge-bsp-gen` does the same, so that the GWA files are identical.

**Possible fix.** Remember the position of each level instead of its name.

## 31. The vector `'0 0 0'` in a COAL script can have another value

**What happens.** `'0 0 0'` gets the value of the first vector in the scripts which has zero as x. The script API uses `'0 1 0'` in `math.gety`, so `math.normalize` returns `'0 1 0'` instead of `'0 0 0'` for a vector without length. This affects only values in expressions: `constant BLACK = '0 0 0'` is right.

**Cause.** The compiler uses equal values only once. `FindLiteral` in `c_compile.cc` compared y and z at the wrong place, one and two bytes after x instead of one and two numbers:

```cpp
G_FLOAT(cn->ofs+1) == comp.literal_value[1]    // ofs counts bytes
```

If x is zero, these bytes are zero too. If it is not, no vector is ever found to be equal, which only wastes memory.

**In Rust.** `is_same` in `crates/edge-coal/src/service/compiler.rs` has the same result.

**Possible fix.** Compare all three numbers. The function then is `earlier == new`.

## 32. A text in a COAL script can be mistaken for a symbol

**What happens.** `print(")")` gives the error "expected ; got )". Other texts which consist of one symbol or keyword can cause this as well, where the compiler looks for this symbol.

**Cause.** The compiler stores texts without their quotes, and compares only the characters (`LEX_Check`), not the kind of token.

**In Rust.** `crates/edge-coal` does the same.

**Possible fix.** Compare the kind of token too.

## 33. Parameters of a COAL function get the wrong names

**What happens.** If a parameter is itself a function with parameters, their names replace the names of the first parameters. In `function f(a, b, c : void(float x, float y))`, the first two parameters are called `x` and `y`.

**Cause.** `PAR_ParseType` and `GLOB_Function` in `c_compile.cc` wrote to the same list, `comp.parm_names`.

**In Rust.** `crates/edge-coal` does the same.

**Possible fix.** Give each list of parameters its own names.

## 34. A COAL error leaves values on the stack

**What happens.** After an error, the next scripts have less space for their variables. After some errors, each script stops with "locals stack overflow".

**Cause.** `RunError` in `c_execute.cc` reset `call_depth`, but not `stack_depth`.

**In Rust.** `crates/edge-coal` does the same.

**Possible fix.** Set the depth of the stack back to zero in `Execution::execute`.

## 35. COAL accepts calls without parameters

**What happens.** `f()` is accepted for a function which needs parameters. They then have the values which happen to be on the stack. Calls with too few parameters are only found if there is at least one.

**Cause.** `EXP_FunctionCall` in `c_compile.cc` counted the parameters only if `)` did not follow.

**In Rust.** `crates/edge-coal` does the same.

**Possible fix.** Compare the number of parameters in each call.

## 36. Mistakes in COAL scripts can crash the program

**What happens.** These mistakes crashed the C++ version:

- the first word of a script is not valid
- an error before the `{` of a function in a module
- a function without result is used as condition
- a very large number is added to a text, or a text grows without end
- a script calls itself so often that the parameters no longer fit on the stack

**Cause.** `c_compile.cc` and `c_execute.cc` did not check these cases. The first one was an exception which nothing caught.

**In Rust.** The script stops with a message, as after other errors.

**Possible fix.** None needed.

## 37. Closing the window can crash the program

**What happens.** When the player closes the window while sound is on, the program sometimes crashes at the very end. Quitting from the menu is not affected. In a test, this happened in 7 of 240 games.

**Cause.** The main loop ends, and `E_Shutdown` in `e_main.cc` was never written (`TODO: E_Shutdown`). The thread of SDL which plays the sound is still running while the program unloads its libraries.

**In Rust.** Fixed: `E_Main` in `src/engine.rs` always calls `I_SystemShutdown` at its end, as the menu does. In the same test, none of 240 games crashed.

**To review: the exit sound.** EDGE always played a sound before it ended, which could still be heard after the window was closed. If the fix cuts it off, the sound must be allowed to finish again before `I_SystemShutdown`.

- **Quitting from the menu** is not changed by the fix. `E_EngineShutdown` still waits 1.5 seconds for the sound before everything is shut down, as in the original 1.35. The longest exit sound of Doom and Doom II takes 1.4 seconds (`DSTELEPT`). A longer one from an add-on would be cut off, also in the original. The window stays open during this time.
- **Closing the window** does not start an exit sound, also not in the original. Sounds of the game which are still playing now stop at once. Before, they stopped when the program ended, a moment later.

Nobody has listened to this yet: the tests have no sound output. If it must change, calling `E_EngineShutdown` at the end of `E_Main` gives the sounds the same 1.5 seconds.

## 38. A bot without a weapon can crash the program

**What happens.** A bot which has no weapon in its hands can crash the program. With `-bots 3 -skill 4 -seed 12345`, this happens on TNT MAP30 after 579 tics, in every version since the first one with a recorder. Scripts which change the weapons of players make it more likely: with a test script, it happened on five more levels.

**Cause.** `BOT_MeleeWeapon` in `cpp/src/p_bot.cc` uses `ready_wp` as an index, but this is -1 (`WPSEL_None`) when no weapon is up. It then reads the memory in front of `weapons`:

```cpp
return bot->pl->weapons[wp_num].info->ammo[0] == AM_NoAmmo;
```

`BOT_Confidence` uses `ready_wp` in the same way.

**In Rust.** `src/play/p_bot.rs` also reads in front of `weapons` and crashes in the same tic.

**Possible fix.** A bot without a weapon counts as having a melee weapon. This changes nothing in games which do not crash, unless the memory in front of `weapons` happens to look like a weapon.

## 39. Loading TNT MAP31 twice changes its checksum

**What happens.** The level data of TNT MAP31 has another checksum (`mapthing_CRC`) when it is loaded for the second time. A savegame made after the first loading is refused after the second one, and the program ends with "Level data does not match". This was found by reading the code, and not tried with a savegame.

**Cause.** `CheckEvilutionBug` in `cpp/src/p_setup.cc` repairs a mistake in this level, a yellow key which is missing in single player. It changed the data in the lump cache, which kept the changed data. The checksum is calculated before the repair, so the next one contained it.

**Fixed for now** on 2027-01-01: `LoadThings` changes its own copy. This stays until the fix below.

**Planned fix, after the migration:** a script which runs when the level is loaded makes the key appear, instead of code for a single level in the engine. `CheckEvilutionBug` can then be deleted, and the data of the level is never changed. The script must only apply to TNT, because Doom II and Plutonia also have a MAP31, and only in single player, where the key is missing. The key is a thing of type 6 at (-2727, -1976).

**Tests:** until then, TNT MAP31 is left out of the comparison of all levels (`EXCLUDED` in `tools/compare/compare.py`).

## 40. The warning about a missing patch uses released memory

**What happens.** If a patch of a wall texture is missing, the warning shows the name of the patch. The name came from a lump which was already released. This did no harm, because the C++ cache never freed anything.

**Cause.** `InstallTextureLumps` in `cpp/src/w_texture.cc` released `PNAMES` too early.

**Fixed** on 2027-01-01: it is released at the end. This fix is accepted.

## 41. A donut without a neighbour crashes the program

**What happens.** The line type *donut* needs a sector inside another one. If the sector has no neighbour at its first line, the program crashes.

**Cause.** `EV_DoDonut` in `cpp/src/p_plane.cc` does not check the result of `P_GetNextSector`, which can be `NULL`.

**In Rust.** `src/play/p_plane.rs` also crashes.

**Possible fix.** Do nothing in this case, as for a sector which is moving already.

## 42. Two glowing things in a sector can stop the game

This and the following bugs were found while the code was translated, not by playing.

**What happens.** If two things in the same sector have a `GLOW_TYPE`, the program can end with a failed assertion when one of them moves or is removed.

**Cause.** `P_SetThingPosition` in `cpp/src/p_blockmap.cc` puts a thing at the start of the list `glow_things`, but does not tell the next one that it has a new neighbour (`dlprev`). `P_UnsetThingPosition` checks this.

**In Rust.** `src/play/p_blockmap.rs` does the same.

**Possible fix.** Set `dlprev` of the next thing, as the other lists do.

## 43. Bots never follow a player

**What happens.** In a cooperative game, a bot should look for a player to support. It finds the player, but then does not follow.

**Cause.** `BOT_LookForEnemies` in `cpp/src/p_bot.cc` takes `them->supportobj` instead of `them`. A player usually supports nobody, so the bot gets nobody too.

**In Rust.** `src/play/p_bot.rs` does the same.

**Possible fix.** Use `them`. Games with bots then take another course.

## 44. A bot reads in front of its ammunition

**What happens.** Nothing that was noticed. The bot can be too confident or too careful for a moment.

**Cause.** `BOT_Confidence` in `cpp/src/p_bot.cc` uses the kind of ammunition as an index. This is -1 for a weapon which needs none, while the bot changes from it to another one.

**In Rust.** `src/play/p_bot.rs` reads the same place.

**Possible fix.** Leave out the check for weapons without ammunition.

## 45. Monsters without a direction read behind a table

**What happens.** A monster which does not move, and has no target and nobody to support, tries to walk to the north first. It should choose any direction.

**Cause.** `P_NewChaseDir` and `P_MapFindCorpse` use the direction as an index in `xspeed`, `yspeed` and `opposite`. These have 8 or 9 entries, but the direction can be up to 12. What is behind them depends on how the program was built.

**Fixed** on 2027-01-02: `direction_speed` in `src/play/p_enemy.rs` gives no speed for these directions, so the monster chooses one at random.

**Effect of the fix.** The game is the same in the demos and on 131 levels of the four games. It changes when a monster without a target cannot move at all, for example in a crowd. The test `directions` has this. It was recorded with the C++ version, with the same fix.

## 46. The seventh shot of a spreader reads behind a table

**What happens.** The attack style of the Mancubus has six shots. If a thing uses it more often without the action `RESET_SPREADER`, the seventh shot has an angle which depends on how the program was built. After this, it starts again with the first one. The Mancubus always resets it in time.

**Cause.** `LaunchOrderedSpread` in `cpp/src/p_action.cc` checks for `count > 12`, but 12 is already too much.

**In Rust.** `src/play/p_action.rs` has a seventh entry with the values which the C++ release build finds there: the thing itself turns by about -0.1 degrees (-1358601). In the C++ release build, they are constants of the program, so they are the same in every game. Another compiler can give others. The result was compared with the original program, and the test `directions` has this too.

**To be reviewed** after the migration.

**Possible fix.** Start again after the sixth shot. This changes the order of shots.

## 47. Infighting searches at a wrong place

**What happens.** With this option, a monster looks for another one near it. On most levels, it looks in a completely different area, and so finds fewer.

**Cause.** `CreateAggression` in `cpp/src/p_action.cc` uses `BLOCKMAP_GET_X` for the y coordinate too. This is only right if the lower left corner of the level has the same x and y.

**In Rust.** `src/play/p_action.rs` does the same.

**Possible fix.** Use `BLOCKMAP_GET_Y`.

## 48. `MLOOK_TURN` does not turn

**What happens.** `MLOOK_TURN` should change the vertical angle by a value, as `TURN` does for the horizontal one. It sets the angle instead, as `MLOOK_FACE` does.

**Cause.** `P_ActMlookTurn` in `cpp/src/p_action.cc` has `=` instead of `+=`.

**In Rust.** `src/play/p_action.rs` does the same.

**Possible fix.** Use `+=`. DDF files may depend on the current behaviour.

## 49. Missiles check their own invulnerability

**What happens.** A missile hits an invulnerable thing as if it could hurt it. There is no damage, because `P_DamageMobj` checks it again. A missile which is invulnerable itself never hurts anything.

**Cause.** `P_MissileContact` in `cpp/src/p_action.cc` checks `object` (the missile) instead of `target`. `P_BulletContact` is right.

**In Rust.** `src/play/p_action.rs` does the same.

**Possible fix.** Check `target`.

## 50. Lines of Hexen levels have the wrong type

**What happens.** Lines of such levels do something else than they should, or nothing.

**Cause.** `LoadHexenLineDefs` in `cpp/src/p_setup.cc` uses the first argument of a line (`args[0]`) instead of its type (`special`).

**In Rust.** `src/play/p_setup.rs` does the same.

**Possible fix.** Use the type. EDGE has no definitions for the lines of Hexen, so this alone does not make these levels work.

## 51. A missile without an attack can crash the program

**What happens.** A missile which was made by the action `SPAWN` belongs to no attack. If it hits a thing with a `WEAKNESS_CLASS`, the program crashes.

**Cause.** `P_MissileContact` in `cpp/src/p_action.cc` calls `Weakness_CheckHit` without checking that there is an attack.

**In Rust.** `src/play/p_action.rs` also crashes.

**Possible fix.** Such a missile hits no weak spot.

## 52. A closed pipe can stop the program from ending

**What happens.** If `stderr` is connected to a program which has ended already, such as `head`, EDGE hangs and uses a whole processor, for example with `edge -version 2>&1 >/dev/null | true`.

**Cause.** `I_SignalHandler` in `cpp/src/unx_system.cc` reports a broken pipe (`SIGPIPE`) on `stderr`. This is the broken pipe, so the message causes the next signal.

**In Rust.** The function is still C++.

**Possible fix.** Ignore `SIGPIPE` without a message.
