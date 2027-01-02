# Comparing two versions of EDGE

These scripts check that a change does not influence the gameplay. They need Python 3, and the WADs of the [gameplay tests](../../README.md): `EDGE_TEST_DOOM`, `EDGE_TEST_DOOM2`, `EDGE_TEST_TNT` and `EDGE_TEST_PLUTONIA`. Games whose WAD is missing are left out.

```sh
tools/compare/compare.py levels --old ../edge-old/target/release/edge --new target/release/edge
```

| Kind | Plays | Needs |
|---|---|---|
| `levels` | 131 of the 132 levels of the four WADs for 2,100 tics, with four players | |
| `options` | 12 levels with 4 sets of options, such as deathmatch, for 4,200 tics | |
| `savegames` | 8 levels, with and without bots. Saves after 700 tics, and loads this after 1,400 | `gdb` |
| `formats` | 3 levels of Doom II, changed into the format of Hexen | |

- Each program must be in `target/release/` of its own copy of the repository, because it finds `edge.wad` there.
- `--only MAP07` plays fewer games, and `--jobs 4` fewer at once.
- The checksums of every tic are compared. When they differ, the script shows the first tic, and keeps the files.
- TNT MAP30 ends with an error in both versions ([bug 38](../../docs/observed-bugs.md#38-a-bot-without-a-weapon-can-crash-the-program)). This counts as the same if the checksums before it are.
- [Bug 45](../../docs/observed-bugs.md#45-monsters-without-a-direction-read-behind-a-table) is fixed in Rust. The games of this tool are still the same, but games with crowds of wandering monsters can differ from the original.
- TNT MAP31 is left out until its repair is replaced after the migration ([bug 39](../../docs/observed-bugs.md#39-loading-tnt-map31-twice-changes-its-checksum)).

## The original C++ version

The last commit with all gameplay in C++ is `e863ec9`. It was compiled with `-ffast-math`, which gives other results, so use the flags of the current `build.rs`:

```sh
git worktree add ../edge-old e863ec9
```

Then, in `build.rs` of the copy, remove `-ffast-math` in both places, and add `.flag("-fno-math-errno")` and `.flag("-ffp-contract=off")` for the C++ code. `data/edge.wad` has to be copied as well.

The contents of the checksum have changed since then. Take the file which calculates it from a later commit, or all checksums differ:

```sh
git checkout 7ddfe70 -- cpp/src/e_statehash.cc
```

## Definitions

`dump_definitions.py` runs inside `gdb`, and writes all definitions and RTS scripts in memory to a file. Two versions which read the same DDF and RTS files must write the same. Its first lines show how to start it.
