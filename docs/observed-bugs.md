# Observed bugs

Bugs of the original C++ code which were noticed during the migration to Rust.

They are **kept for now**, so that the Rust code can be compared with the C++ code. Where the Rust code already differs, the entry says so. They are reviewed after the migration. Add new entries at the end, with the same headings.

| | Bug | Affects | Status |
|---|---|---|---|
| 1 | [`PNAMES` of the main WAD is not used](#1-pnames-of-the-main-wad-is-not-used) | Wall textures of some add-on WADs | Kept, for review |
| 2 | [Long messages overflow a buffer](#2-long-messages-overflow-a-buffer) | Console messages over 1,023 bytes | Kept in C++, avoided in Rust |
| 3 | [Lump names with nine letters are accepted](#3-lump-names-with-nine-letters-are-accepted) | Mistakes in DDF files | Kept in C++, not in `edge-lump` |
| 4 | [`PLAYPAL` is loaded twice](#4-playpal-is-loaded-twice) | Nothing yet, but the lump is never released | Kept, fix planned with the lump cache |
| 5 | [The order of lumps with the same name is not defined](#5-the-order-of-lumps-with-the-same-name-is-not-defined) | WADs with duplicate lumps | Kept in C++, decided for `edge-lump` |
| 6 | [`#VERSION` in DDF files is calculated wrongly](#6-version-in-ddf-files-is-calculated-wrongly) | DDF files with some version numbers | Kept |
| 7 | [A backslash makes a DDF `#DEFINE` swallow the rest of the file](#7-a-backslash-makes-a-ddf-define-swallow-the-rest-of-the-file) | DDF files with such a `#DEFINE` | Kept |
| 8 | [An RTS `#DEFINE` cannot be changed or forgotten](#8-an-rts-define-cannot-be-changed-or-forgotten) | Add-ons with several RTS scripts | Kept |
| 9 | [`DAMAGE_MONSTERS` with a tag gives a warning](#9-damage_monsters-with-a-tag-gives-a-warning) | RTS scripts, mostly in strict mode | Kept |
| 10 | [Hyphens in the names of DDF entries are ignored](#10-hyphens-in-the-names-of-ddf-entries-are-ignored) | Replaced textures of TNT and Plutonia | Kept |
| 11 | [The last name in Boom's `ANIMATED` lump is not cut off](#11-the-last-name-in-booms-animated-lump-is-not-cut-off) | Damaged lumps | Kept |
| 12 | [Sounds with long names are mixed up](#12-sounds-with-long-names-are-mixed-up) | Add-ons with such sounds | Kept |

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

**In Rust.** `LumpName::new` in `crates/edge-lump` refuses names over eight letters. A DDF file with a nine-letter name which works today will no longer find its lump.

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

**In Rust.** Not ported yet. With the planned automatic release, the mistake is not possible.

**Possible fix.** Remove the first call. This is step 1 in [lump-cache.md](lump-cache.md#steps).

## 5. The order of lumps with the same name is not defined

**What happens.** When one WAD has several lumps with the same name and kind, it is not defined which one is used. It can change when other WADs are loaded.

**Cause.** `SortLumps` in `cpp/src/w_wad.cc` sorts by name, file and kind. Lumps for which all three are equal end up in any order, because the `QSORT` macro is not a stable sort. `SortSpriteLumps` has the same problem with sprites.

In the main WADs of Doom, Doom II, TNT and Plutonia and in the Master Levels, such lumps have the same contents. The exceptions are the parts of maps, such as `THINGS`, which are never found by name.

**In Rust.** `edge-lump` always uses the last one in the WAD. This was decided on 2026-12-31. For sprites, the last one is listed first, because `InstallSpriteLump` uses the first one it gets. A level which appears twice is different: the first one counts, as in C++.

**Possible fix.** Add the lump number as the last criterion in both sorts. This is not needed if `edge-lump` replaces the C++ code.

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
