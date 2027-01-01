//! Unit tests for `src/service/tokenising_def_service.rs`.

use std::path::Path;

use edge_core::domain::Definitions;
use edge_ddf::domain::DefKind;
use edge_ddf::service::DefService;
use edge_parse::domain::Strictness;

use crate::common::{FakeDefinitions, service, source};

#[test]
fn all_texts_are_loaded_in_their_order() {
    let texts = vec![source("A", b"<THINGS>[A]"), source("B", b"<THINGS>\n#CLEARALL\n[B]")];
    let service = service(FakeDefinitions(DefKind::Things, texts), Strictness::Strict);
    let files = service.load(DefKind::Things).unwrap();
    let files: Vec<_> = files.iter().map(|f| (f.clear_all, f.entries[0].name.as_str())).collect();
    assert_eq!(files, [(false, "A"), (true, "B")]);
    assert!(service.load(DefKind::Lines).unwrap().is_empty());
}

#[test]
fn the_standard_definitions_have_no_mistakes() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/doom");
    let service = service(FakeDefinitions(DefKind::Things, Vec::new()), Strictness::Strict);
    for kind in DefKind::ALL {
        let text = std::fs::read(directory.join(kind.file_name())).unwrap();
        assert_eq!(DefKind::detect(&text).unwrap(), kind);
        let file = service.parse(kind, &source(kind.file_name(), &text)).unwrap();
        assert!(!file.entries.is_empty(), "{kind:?}");
    }
}

#[test]
fn the_standard_definitions_become_models() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/doom");
    let service = service(FakeDefinitions(DefKind::Things, Vec::new()), Strictness::Strict);
    let mut definitions = Definitions::default();
    for kind in DefKind::ALL {
        let text = std::fs::read(directory.join(kind.file_name())).unwrap();
        let file = service.parse(kind, &source(kind.file_name(), &text)).unwrap();
        service.apply(&file, &mut definitions).unwrap();
    }
    // the same numbers as in the C++ version
    assert_eq!(definitions.sounds.len(), 119);
    assert_eq!(definitions.animations.len(), 23);
    assert_eq!(definitions.switches.len(), 40);
    assert_eq!(definitions.playlist.len(), 66);
    assert_eq!(definitions.attacks.len(), 38);
    assert_eq!(definitions.weapons.len(), 9);
    assert_eq!(definitions.things.len(), 172);
    assert_eq!(definitions.lines.len(), 452);
    assert_eq!(definitions.sectors.len(), 69);
    assert_eq!(definitions.levels.len(), 68);
    assert_eq!(definitions.colourmaps.len(), 55);
    assert_eq!(definitions.images.len(), 21);
    assert_eq!(definitions.styles.len(), 11);
    assert_eq!(definitions.fonts.len(), 8);
    assert_eq!(definitions.games.len(), 6);
    assert_eq!(definitions.languages.names().len(), 7);
}
