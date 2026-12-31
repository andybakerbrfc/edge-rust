# Lump cache

How the cache in `cpp/src/w_wad.cc` could move to `crates/edge-lump`. This is a plan: nothing here is written yet.
It is part of [step 2 of the migration](rust-migration.md#step-2-wad-and-resources).

## Summary

- **The cache is needed for sharing, not for speed.** Reading a lump takes about 1 µs. What matters is that data stays in place while C++ uses it.
- **Recommendation:** keep a lump in memory only while somebody uses it. Rust releases it automatically.
- **C++ keeps its functions.** `W_CacheLumpNum` and `W_DoneWithLump` stay, as a thin layer over the Rust code.
- **The main risk is C++ code that uses a lump after releasing it.** Today this does no harm, because the C++ cache never frees anything. See [Risks](#risks).

## How it works in C++

| Function | Does | Calls outside `w_wad.cc` |
|---|---|---|
| `W_CacheLumpNum`, `W_CacheLumpName` | Loads a lump if needed, adds one user, returns a pointer | 23 |
| `W_DoneWithLump` | Removes one user | 28 |
| `W_LoadLumpNum`, `W_ReadLumpAlloc` | Returns a copy which the caller frees | 2 |
| `W_OpenLump` | Returns an `epi::file_c` which reads from the WAD | 7 |
| `W_DoneWithLump_Flushable`, `W_PreCacheLumpNum`, `W_PreCacheLumpName`, `W_LoadLumpName`, `W_CacheInfo` | | None |

There are more releases than loads because some functions return early. `s_music.cc` contains one more of each, in code which is disabled with `#if 0`.

**Nothing is ever freed.** `W_DoneWithLump` moves a lump to a list of lumps which may be freed, but `FreeLump` is disabled with `#if 0`, and nothing reads the list. Every lump which was used once stays in memory until the program ends.

Two mistakes in the C++ code:

- `V_InitPalette` loads `PLAYPAL` twice and releases it once. The first call can be removed.
- `W_DoneWithLump_Flushable` changes the wrong memory unless `DEVELOPERS` is defined. Nothing calls it, so it is not ported.

## Measurements

Startup and one level, 1000 tics, with sound and music:

| Level | Calls | Read from disk | Kept in memory at the end | Most in use at once |
|---|---:|---:|---:|---:|
| Doom E1M1 | 552 | 343 | 1.0 MB | 3 lumps, 57 kB |
| Doom E1M8 | 509 | 375 | 1.0 MB | 3 lumps, 57 kB |
| Doom II MAP01 | 436 | 285 | 1.0 MB | 3 lumps, 57 kB |
| Doom II MAP15 | 1,209 | 832 | 2.5 MB | 3 lumps, 82 kB |

- **Almost all calls are during startup and level loading.** E1M1 needs 550 calls for its first tic, and 2 more in the next 999.
- **Reading is fast.** `edge-lump` reads all 2,919 lumps of `DOOM2.WAD` in 2.5 ms, about 1 µs each. This is with the file already in the memory of the operating system. The first read from a slow disk takes longer, with or without a cache.
- **The cache saves little.** For E1M1 it avoids 209 reads, or about 0.2 ms.

## Design

### In Rust

`LumpService::read` returns shared data instead of a `Vec<u8>`:

```rust
pub trait LumpService {
    fn read(&self, id: LumpId) -> Result<LumpData, LumpError>;
    // ...
}

/// The contents of a lump. Cloning it does not copy them.
#[derive(Clone)]
pub struct LumpData(Arc<[u8]>);     // can be used like a &[u8]
```

This is the automatic release: the memory is freed when the last `LumpData` goes out of scope, even after an error. Nobody has to call `W_DoneWithLump`, and using data after its release does not compile.

`SharingLumpService` is a second implementation of `LumpService`, around another one:

```rust
pub struct SharingLumpService<S: LumpService> {
    lumps: S,
    in_use: Mutex<HashMap<LumpId, Weak<[u8]>>>,
}
```

- `read` returns the data which is in use, or reads the lump. All other methods are passed on.
- A `Weak` does not keep the data alive, so there is nothing to clean up at a limit. An entry without data is replaced by the next read.
- The `Mutex` allows other threads to read lumps, which the music player may need later. It is not locked while reading from disk. Two threads may then read the same lump at once, which does no harm.

It is separate from `IndexedLumpService`, so each can be tested alone, and the cache can be changed or left out.

### For C++

The C functions are not part of `edge-lump`. They go into the `edge` crate, in `src/w_wad.rs`, and keep their C names. This is the only part with `unsafe`.

```rust
struct CLump { data: LumpData, users: usize }

static IN_USE: Mutex<BTreeMap<usize, CLump>>;    // by address of the data
```

- `W_CacheLumpNum` stores the `LumpData` with one user more, and returns its address.
- `W_DoneWithLump` finds it by address and removes one user. The last one drops the `LumpData`.
- An unknown address ends the program with `I_Error`, as the `DEVELOPERS` build does today.

C++ needs four things that Rust code does not:

1. **A fixed address.** An `Arc<[u8]>` never moves its data.
2. **A different address for each lump,** even for empty ones. The data for C++ therefore gets one zero byte at the end. It also ends the text in lumps which are read as text, as `W_ReadLumpAlloc` does.
3. **Alignment.** C++ reads `int` and `short` values directly from the data. An `Arc<[u8]>` was aligned to 16 bytes in a test with 5,000 sizes, but Rust does not guarantee it. A test should check this.
4. **The disk icon.** `W_ReadLump` sets `display_disk`. The new function sets it too, when it really reads. The comment moves with it:

   ```text
   -KM- 1998/07/31 This puts the loading icon in the corner of the screen :-)
   ```

### `W_OpenLump`

It returns an `epi::file_c` which shares the open file of the WAD. In Rust, the file belongs to `edge-lump`, so this no longer works.

Replace it with the existing `epi::mem_file_c`, which copies the data of the lump and then releases it. Most callers read the whole lump. `r_image.cc` reads only the start of each image, so it copies more than it needs, but the largest lump in `DOOM2.WAD` has only 78 kB. The callers do not change.

## Alternatives

| | Keeps in memory | For | Against |
|---|---|---|---|
| **A. Only lumps in use** (recommended) | Under 0.1 MB | Simple. Mistakes show up at once, not at random | Reads some lumps again |
| B. Everything, as in C++ | 1 to 2.5 MB for one level, more with each level | Hides mistakes in C++ code | Grows until the program ends. The mistakes stay |
| C. Up to a limit, oldest freed first | The limit | Avoids most repeated reads | Saves well under a millisecond per level. Mistakes appear only when the limit is reached, so they are hard to find |

If A turns out to be too slow somewhere, `SharingLumpService` can become C without changes for its users.

## Risks

**C++ code may use a lump after releasing it.** This works by accident today. With A it reads freed memory. What is known:

- All 23 calls are in 7 files: `p_setup.cc`, `w_texture.cc`, `r_doomtex.cc`, `r_colormap.cc`, `r_image.cc`, `r_sky.cc` and `e_bridge.cc`.
- Music is not affected. It is read with `W_OpenLump` into memory which belongs to the player.
- Nobody may write to the data, because it is shared. The pointers in `p_setup.cc` which are not `const` must be checked for this.

To find mistakes, before the change goes in:

1. Read all 23 places and note where the pointer is last used.
2. In debug builds, overwrite the data of a lump when its last user releases it.
3. Run the gameplay tests with GCC's AddressSanitizer, which stops at the first use of freed memory. The gameplay tests load only four levels, so also start every level of the four main WADs once.

## Steps

Each step is a separate commit, and the gameplay tests must pass after each one.

1. **Fix `V_InitPalette`** in C++.
2. **`LumpData` and `SharingLumpService`** in `edge-lump`, with tests. The engine does not use them yet.
3. **Make the C++ cache free lumps** when their last user is done, and look for mistakes as described above. This finds them while everything else is still the old code.
4. **`W_OpenLump` with `mem_file_c`,** still in C++.
5. **`src/w_wad.rs`:** connect `edge-lump` to the engine, with all other `W_` functions of `w_wad.cc`. An adapter for the node builder calls `GB_BuildNodes`. `W_ReadDDF` and the console commands stay in C++ at first.
6. **Delete the C++ cache** and the functions which nobody calls.

## Tests

- Two reads at the same time return the same data. After both are released, the next one reads again.
- A failed read is not remembered.
- C interface: nested use of one lump, two empty lumps, alignment, the zero at the end, and release of an unknown address.
- Loading every level gives the same checksums as before (`mapsector_CRC`, `mapline_CRC`, `mapthing_CRC`).

## Decisions needed

| | Question | Recommendation |
|---|---|---|
| 1 | Keep only lumps in use (A), everything (B), or up to a limit (C)? | A |
| 2 | Make the C++ cache free lumps first (step 3)? | Yes. Otherwise mistakes in old code look like mistakes in the new code |
| 3 | Replace `W_OpenLump` by a copy in memory? | Yes |
