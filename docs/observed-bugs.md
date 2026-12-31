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
