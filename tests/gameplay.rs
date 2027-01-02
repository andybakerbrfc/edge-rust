//! Proves that gameplay is still the same as in the original C++ version.
//!
//! Each file in tests/gameplay/ has a checksum of the game state for every
//! tic of a one minute game with three bots.  They were recorded with the
//! original EDGE 1.35 source, plus cpp/src/e_statehash.cc and a fixed seed, but
//! without -ffast-math: Rust has only standard floating point, see
//! docs/rust-migration.md.
//! `directions` was recorded with bug 45 of docs/observed-bugs.md corrected in the
//! C++ source, in the same way as in Rust.
//! When the checksum gets new contents, they have to be made again in the same
//! way: with commit e863ec9 of this repository, not with the current code.  In
//! its build.rs, the two places with -ffast-math must be changed as in the
//! current one.
//!
//! These tests need the Doom WADs and OpenGL, but do not open a window:
//!
//!     EDGE_TEST_DOOM=/path/to/DOOM.WAD EDGE_TEST_DOOM2=/path/to/DOOM2.WAD \
//!         cargo test --release --test gameplay -- --ignored

mod common;

use std::path::{Path, PathBuf};

fn check(wad_variable: &str, map: &str) {
    check_with_files(wad_variable, map, map, &[]);
}

/// Compares a game with the recording of this name.  `files` are for the option
/// `-file`.
fn check_with_files(wad_variable: &str, map: &str, name: &str, files: &[PathBuf]) {
    check_with_options(wad_variable, map, name, files, &["-skill", "4"]);
}

fn check_with_options(
    wad_variable: &str,
    map: &str,
    name: &str,
    files: &[PathBuf],
    options: &[&str],
) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let expected = root.join(format!("tests/gameplay/{name}.txt"));
    let expected = std::fs::read_to_string(expected).unwrap();
    let expected: Vec<&str> = expected.lines().collect();

    let home = common::new_home(&format!("gameplay-{name}"));
    let recording = home.join("state.txt");
    common::run(
        common::game(wad_variable, &home)
            .args(["-warp", map, "-bots", "3", "-seed", "12345"])
            .args(options)
            .arg("-record-state")
            .arg(&recording)
            .args(["-record-tics", &expected.len().to_string()])
            .args(if files.is_empty() { None } else { Some("-file") })
            .args(files),
    );

    let actual = std::fs::read_to_string(&recording).unwrap();
    let actual: Vec<&str> = actual.lines().collect();
    if let Some(tic) = (0..expected.len()).find(|&i| actual.get(i) != Some(&expected[i])) {
        panic!("{name}: the game differs from the original from tic {tic}");
    }
}

#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom_e1m1() {
    check("EDGE_TEST_DOOM", "E1M1");
}

#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom_e1m8() {
    check("EDGE_TEST_DOOM", "E1M8");
}

/// Has teleporters, among other things.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom_e4m7() {
    check("EDGE_TEST_DOOM", "E4M7");
}

/// Monsters and items come back, and monsters are fast.  This game has two minutes.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn nightmare() {
    let options = ["-skill", "5", "-fast", "-itemrespawn", "-blood"];
    check_with_options("EDGE_TEST_DOOM2", "MAP08", "nightmare", &[], &options);
}

/// The bots fight against each other, and the monsters too.  This game has two
/// minutes.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn deathmatch() {
    let options = ["-skill", "3", "-deathmatch", "-infight"];
    check_with_options("EDGE_TEST_DOOM", "E1M3", "deathmatch", &[], &options);
}

/// The things and lines are in the format of Hexen.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn hexen_format() {
    check_changed_map("hexen_format", |map| {
        let things = map.lumps[THINGS].1.chunks_exact(10).enumerate().flat_map(|(i, thing)| {
            let mut hexen = vec![0; 20];
            hexen[0] = (i % 7) as u8; // tag
            hexen[2..6].copy_from_slice(&thing[..4]);
            hexen[6] = [0, 8, 24][i % 3]; // height above the floor
            hexen[8..14].copy_from_slice(&thing[4..]);
            hexen
        });
        let lines = map.lumps[LINEDEFS].1.chunks_exact(14).flat_map(|line| {
            let is_door = line[7] == 0 && [1, 26, 27, 28, 31, 117].contains(&line[6]);
            let mut hexen = vec![0; 16];
            hexen[..6].copy_from_slice(&line[..6]);
            // EDGE uses the first argument as the type, see bug 50
            hexen[7] = if is_door { line[6] } else { 0 };
            hexen[12..].copy_from_slice(&line[10..]);
            hexen
        });
        let (things, lines) = (things.collect(), lines.collect());
        map.lumps[THINGS].1 = things;
        map.lumps[LINEDEFS].1 = lines;
        map.lumps.push((b"BEHAVIOR".to_vec(), b"ACS\0\0\0\0\0".to_vec()));
    });
}

/// Uses the actions of monsters, weapons, lines and scripts which are only
/// used by mods.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn features_of_mods() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gameplay/features");
    let files = ["attacks.ddf", "things.ddf", "weapons.ddf", "lines.ddf", "sectors.ddf", "script.rts"];
    let files = files.map(|file| directory.join(file));
    check_with_files("EDGE_TEST_DOOM", "E1M1", "features", &files);
}

/// Has things which cannot move at first, so that they have no direction, and a spreader
/// which is never reset.  See bugs 45 and 46 in docs/observed-bugs.md.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn directions() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gameplay/directions");
    let files = ["attacks.ddf", "things.ddf", "script.rts"].map(|file| directory.join(file));
    check_with_files("EDGE_TEST_DOOM", "E1M1", "directions", &files);
}

/// Has wind, currents, point forces and a fading light, which the standard levels
/// do not have.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn forces() {
    check_changed_map("forces", |map| {
        // three things near the start attract others
        for thing in [31, 32, 140] {
            map.set(THINGS, thing * 10 + 6, 5001);
        }
        // the direction and length of a line are those of the force
        for (line, special) in [(10, 30110), (461, 30111), (0, 30112)] {
            map.set(LINEDEFS, line * 14 + 6, special);
            map.set(LINEDEFS, line * 14 + 8, TAG);
        }
        for sector in map.tag_sectors() {
            // pushes, in the format of Boom
            map.set(SECTORS, sector * 26 + 22, 0x0200);
        }
    });
}

/// Has the silent teleporters of Boom, which lead to a line or keep the position
/// and speed.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn teleporters() {
    check_changed_map("teleporters", |map| {
        map.tag_sectors();
        // the destination of the third kind
        map.set(THINGS, 32 * 10 + 6, 14);

        let lines = map.lumps[LINEDEFS].1.clone();
        let two_sided = |line: &[u8]| line[4] & 4 != 0 && line[6..10] == [0; 4];
        let lines = lines.chunks_exact(14).enumerate().filter(|(_, line)| two_sided(line));
        for (count, (line, _)) in lines.enumerate() {
            // two lines with the same tag lead to each other
            let pair = 100 + (count / 8) as u16 * 2;
            let (special, tag) = match count % 8 {
                0 | 1 => (30120, TAG),
                2 | 3 => (244, pair),
                4 | 5 => (263, pair + 1),
                _ => continue,
            };
            map.set(LINEDEFS, line * 14 + 6, special);
            map.set(LINEDEFS, line * 14 + 8, tag);
        }
    });
}

/// Has a second floor which blocks movement and sight, in all rooms which are high
/// enough.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn extrafloors() {
    check_changed_map("extrafloors", |map| {
        // the heights of sector 3 are those of the floor, and line 31 is in front
        // of it
        const CONTROL: usize = 3;
        map.set(SECTORS, CONTROL * 26, 66);
        map.set(SECTORS, CONTROL * 26 + 2, 74);
        map.set(LINEDEFS, 31 * 14 + 6, 30130);
        map.set(LINEDEFS, 31 * 14 + 8, TAG);

        let sectors = map.lumps[SECTORS].1.clone();
        let height = |sector: &[u8], at| i16::from_le_bytes([sector[at], sector[at + 1]]);
        for (i, sector) in sectors.chunks_exact(26).enumerate() {
            let is_high = height(sector, 0) <= 8 && height(sector, 2) >= 96;
            if i != CONTROL && is_high && sector[24..] == [0, 0] {
                map.set(SECTORS, i * 26 + 24, TAG);
            }
        }
    });
}

/// For sectors, and the lines which belong to them.
const TAG: u16 = 99;

// The positions of lumps after the name of their map.
const THINGS: usize = 1;
const LINEDEFS: usize = 2;
const SECTORS: usize = 8;

/// A map from the WAD of the user, which the tests change.  This repository
/// cannot contain it.
struct Map {
    /// The lumps from the name of the map to BLOCKMAP.
    lumps: Vec<(Vec<u8>, Vec<u8>)>,
}

impl Map {
    fn read(wad_variable: &str, name: &str) -> Map {
        let wad = std::fs::read(std::env::var_os(wad_variable).unwrap()).unwrap();
        let number = |at: usize| u32::from_le_bytes(wad[at..at + 4].try_into().unwrap()) as usize;
        let entries = (0..number(4)).map(|i| number(8) + i * 16);
        let lumps = entries
            .map(|entry| (wad[entry + 8..entry + 16].to_vec(), number(entry), number(entry + 4)))
            .skip_while(|(lump, ..)| lump.strip_prefix(name.as_bytes()) != Some(&[0; 4]))
            .take(11)
            .map(|(lump, start, size)| (lump, wad[start..start + size].to_vec()))
            .collect();
        Map { lumps }
    }

    /// Changes a number in a lump.
    fn set(&mut self, lump: usize, at: usize, value: u16) {
        self.lumps[lump].1[at..at + 2].copy_from_slice(&value.to_le_bytes());
    }

    /// Gives `TAG` to all sectors without a tag, and returns their numbers.
    fn tag_sectors(&mut self) -> Vec<usize> {
        let sectors = self.lumps[SECTORS].1.chunks_exact(26).enumerate();
        let sectors: Vec<usize> =
            sectors.filter(|(_, sector)| sector[24..] == [0, 0]).map(|(i, _)| i).collect();
        for sector in &sectors {
            self.set(SECTORS, sector * 26 + 24, TAG);
        }
        sectors
    }

    fn write(&self, path: &Path) {
        let mut contents: Vec<u8> = Vec::new();
        let mut directory: Vec<u8> = Vec::new();
        for (name, data) in &self.lumps {
            directory.extend((12 + contents.len() as u32).to_le_bytes());
            directory.extend((data.len() as u32).to_le_bytes());
            directory.extend(name);
            contents.extend(data);
        }
        let mut file = b"PWAD".to_vec();
        file.extend((self.lumps.len() as u32).to_le_bytes());
        file.extend((12 + contents.len() as u32).to_le_bytes());
        file.extend(contents);
        file.extend(directory);
        std::fs::write(path, file).unwrap();
    }
}

/// Plays a changed E1M1 with the definitions in `tests/gameplay/changed_map/`.
fn check_changed_map(name: &str, change: impl Fn(&mut Map)) {
    let mut map = Map::read("EDGE_TEST_DOOM", "E1M1");
    change(&mut map);
    let file = common::new_home(&format!("gameplay-{name}-map")).join("map.wad");
    map.write(&file);

    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/gameplay/changed_map");
    let files = [directory.join("things.ddf"), directory.join("lines.ddf"), file];
    check_with_files("EDGE_TEST_DOOM", "E1M1", name, &files);
}

#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map01() {
    check("EDGE_TEST_DOOM2", "MAP01");
}

#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map07() {
    check("EDGE_TEST_DOOM2", "MAP07");
}

/// Has pain elementals, among other things.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map11() {
    check("EDGE_TEST_DOOM2", "MAP11");
}

/// Has arch-viles, revenants and teleporters, among other things.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map16() {
    check("EDGE_TEST_DOOM2", "MAP16");
}

/// Has the boss brain and teleporters.
#[test]
#[ignore = "needs the Doom WADs and OpenGL"]
fn doom2_map30() {
    check("EDGE_TEST_DOOM2", "MAP30");
}
