//! Unit tests for `src/w_ddf.rs`.

use std::cell::RefCell;

use edge::w_ddf::{DefinitionFile, DefinitionSources, W_ReadDDF, extra_language_lump};
use edge_core::domain::Definitions;
use edge_ddf::domain::DefError;
use edge_lump::domain::LumpData;
use edge_parse::domain::Strictness;

/// A file with lumps.
fn file(lumps: &[(&str, &[u8])]) -> DefinitionFile {
    let lumps = lumps
        .iter()
        .map(|(name, text)| ((*name).to_owned(), LumpData::from(*text)));
    DefinitionFile {
        path: "test.wad".to_owned(),
        lumps: lumps.collect(),
        ..Default::default()
    }
}

/// The definitions which the engine always needs.
fn standard() -> DefinitionFile {
    DefinitionFile {
        is_standard: true,
        ..file(REQUIRED)
    }
}

const REQUIRED: &[(&str, &[u8])] = &[
    ("DDFLANG", b"<LANGUAGES>\n[ENGLISH]\nHello=\"standard\";\n"),
    (
        "DDFCOLM",
        b"<COLOURMAPS>\n[NORMAL]\nLUMP=COLORMAP;START=0;LENGTH=32;\n",
    ),
    ("DDFFONT", b"<FONTS>\n[F]\nTYPE=IMAGE;\n"),
    ("DDFSTYLE", b"<STYLES>\n[DEFAULT]\nTEXT.FONT=F;\n"),
    (
        "DDFTHING",
        b"<THINGS>\n[BLOOD]\n[ITEM_RESPAWN]\n[RESPAWN_FLASH]\n",
    ),
    ("DDFGAME", b"<GAMES>\n[DOOM]\n"),
    ("DDFLEVL", b"<LEVELS>\n[MAP01]\nEPISODE=DOOM;\n"),
];

fn sources(files: Vec<DefinitionFile>) -> DefinitionSources {
    DefinitionSources {
        files,
        external: None,
        extra_language: None,
    }
}

fn read(sources: &DefinitionSources) -> Result<Definitions, DefError> {
    W_ReadDDF(sources, Strictness::Warn, true, |_| ())
}

fn hello(definitions: &Definitions) -> String {
    definitions
        .languages
        .own_text(0, "Hello")
        .unwrap()
        .to_owned()
}

#[test]
fn a_later_file_replaces_earlier_definitions() {
    let mod_file = file(&[("DDFLANG", b"<LANGUAGES>\n[ENGLISH]\nHello=\"mod\";\n")]);
    assert_eq!(
        hello(&read(&sources(vec![standard()])).unwrap()),
        "standard"
    );
    assert_eq!(
        hello(&read(&sources(vec![standard(), mod_file])).unwrap()),
        "mod"
    );
}

#[test]
fn progress_is_reported_after_each_kind() {
    let steps = RefCell::new(Vec::new());
    let report = |step| steps.borrow_mut().push(step);
    W_ReadDDF(&sources(vec![standard()]), Strictness::Warn, true, report).unwrap();
    assert_eq!(*steps.borrow(), (0..16).collect::<Vec<_>>());
}

#[test]
fn files_without_definitions_are_an_error() {
    let result = read(&sources(vec![file(&[("SWITCHES", b"")])]));
    assert!(matches!(result, Err(DefError::Missing(_))));
}

#[test]
fn the_extra_language_follows_the_standard_one() {
    let extra = LumpData::from(&b"<LANGUAGES>\n[ENGLISH]\nHello=\"TNT\";\n"[..]);
    let mut sources = sources(vec![standard()]);
    sources.extra_language = Some(("TNTLANG".to_owned(), extra));
    assert_eq!(hello(&read(&sources).unwrap()), "TNT");

    // a mod which comes later still wins
    sources.files.push(file(&[(
        "DDFLANG",
        b"<LANGUAGES>\n[ENGLISH]\nHello=\"mod\";\n",
    )]));
    assert_eq!(hello(&read(&sources).unwrap()), "mod");
}

#[test]
fn external_definitions_replace_the_standard_ones_only() {
    let directory = std::env::temp_dir().join(format!("edge-w_ddf-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    // a second standard file, which has to be ignored
    let ignored = file(&[("DDFLANG", b"<LANGUAGES>\n[ENGLISH]\nHello=\"ignored\";\n")]);
    let ignored = DefinitionFile {
        is_standard: true,
        ..ignored
    };
    let others: Vec<_> = REQUIRED
        .iter()
        .filter(|(name, _)| *name != "DDFLANG")
        .copied()
        .collect();
    let sources = DefinitionSources {
        files: vec![ignored, file(&others)],
        external: Some(directory.clone()),
        extra_language: None,
    };
    std::fs::write(directory.join("language.ldf"), REQUIRED[0].1).unwrap();
    let result = read(&sources);
    std::fs::remove_dir_all(&directory).unwrap();
    assert_eq!(hello(&result.unwrap()), "standard");
}

/// An entry of `SWITCHES`: two names with nine bytes, and the game.
fn boom_switch(off: &str, on: &str) -> Vec<u8> {
    let mut entry = vec![0; 20];
    entry[..off.len()].copy_from_slice(off.as_bytes());
    entry[9..9 + on.len()].copy_from_slice(on.as_bytes());
    entry[18] = 1;
    entry.resize(40, 0);
    entry
}

#[test]
fn a_boom_lump_follows_the_ddf_of_its_file() {
    let boom = boom_switch("SW1BOOM", "SW2BOOM");
    let first = file(&[
        ("SWITCHES", &boom),
        (
            "DDFSWTH",
            b"<SWITCHES>\n[A]\nOFF_TEXTURE=SW1A;ON_TEXTURE=SW2A;\n",
        ),
    ]);
    let second = file(&[(
        "DDFSWTH",
        b"<SWITCHES>\n[B]\nOFF_TEXTURE=SW1B;ON_TEXTURE=SW2B;\n",
    )]);
    let definitions = read(&sources(vec![standard(), first, second])).unwrap();
    let textures: Vec<&str> = definitions
        .switches
        .iter()
        .map(|switch| switch.off_texture.as_str())
        .collect();
    assert_eq!(textures, ["SW1A", "SW1BOOM", "SW1B"]);
}

#[test]
fn colourmaps_of_boom_need_no_definition() {
    let mut boom = file(&[]);
    boom.colourmaps = [
        ("SMALL", 255),
        ("ONE", 256),
        ("LARGE", 34 * 256),
        ("normal", 512),
    ]
    .map(|(name, size)| (name.to_owned(), size))
    .into();
    let definitions = read(&sources(vec![standard(), boom])).unwrap();
    let maps: Vec<(&str, &str, i32)> = definitions
        .colourmaps
        .iter()
        .map(|map| (map.name.as_str(), map.lump_name.as_str(), map.length))
        .collect();
    // the last one replaces a definition
    assert_eq!(
        maps,
        [
            ("normal", "normal", 2),
            ("ONE", "ONE", 1),
            ("LARGE", "LARGE", 32)
        ]
    );
}

#[test]
fn only_tnt_and_plutonia_have_an_extra_language() {
    assert_eq!(extra_language_lump(b"/wads/tnt.wad"), Some("TNTLANG"));
    assert_eq!(extra_language_lump(b"PLUTONIA.WAD"), Some("PLUTLANG"));
    assert_eq!(extra_language_lump(b"/tnt/doom2.wad"), None);
}
