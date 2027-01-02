//! Unit tests for `src/service/checking_def_completion_service.rs`.

use std::path::Path;

use edge_core::domain::{Definitions, ImageNamespace, StateId};
use edge_ddf::domain::DefKind;
use edge_ddf::service::{CheckingDefCompletionService, DefCompletionService, DefService};
use edge_parse::domain::Strictness;

use crate::common::{FakeDefinitions, apply, load, service, source};

/// The least which the engine needs, except things.
const MINIMUM: [(DefKind, &str); 5] = [
    (DefKind::Languages, "[ENGLISH] A=\"a\";"),
    (DefKind::Fonts, "[F] TYPE=IMAGE;"),
    (DefKind::Styles, "[DEFAULT] TEXT.FONT=F;"),
    (DefKind::Games, "[G]"),
    (DefKind::Levels, "[MAP01] EPISODE=G;"),
];
const EFFECTS: &str = "[BLOOD] [ITEM_RESPAWN] [RESPAWN_FLASH] ";

fn complete(definitions: &mut Definitions) -> Result<(), String> {
    let service = CheckingDefCompletionService::new(false);
    service
        .complete(definitions)
        .map_err(|error| error.to_string())
}

/// The minimum, with effects, and with these definitions.
fn with(kind: DefKind, text: &str) -> Definitions {
    let mut definitions = load(&MINIMUM);
    apply(
        DefKind::Things,
        EFFECTS,
        Strictness::Strict,
        &mut definitions,
    )
    .unwrap();
    apply(kind, text, Strictness::Strict, &mut definitions).unwrap();
    definitions
}

#[test]
fn the_engine_needs_some_definitions() {
    let messages = [
        "Missing languages !",
        "There are no fonts defined in DDF !",
        "There are no styles defined in DDF !",
        "There are no games defined in DDF !",
        "There are no levels defined in DDF !",
    ];
    for (i, message) in messages.into_iter().enumerate() {
        let mut others = MINIMUM.to_vec();
        others.remove(i);
        // a style needs its font
        if i == 1 {
            others[1].1 = "[DEFAULT]";
        }
        assert_eq!(complete(&mut load(&others)).unwrap_err(), message);
    }
    assert_eq!(complete(&mut load(&MINIMUM)), Ok(()));
}

#[test]
fn the_default_style_must_exist() {
    let mut definitions = load(&MINIMUM);
    definitions.styles[0].name = "OTHER".to_owned();
    let error = complete(&mut definitions).unwrap_err();
    assert_eq!(error, "Styles.ddf is missing the [DEFAULT] style.");
}

#[test]
fn essential_images_are_added_if_they_are_missing() {
    let mut definitions = with(
        DefKind::Images,
        "[GFX:DLIGHT_EXP] IMAGE_DATA=COLOUR:#FF0000; [TEX:CON_FONT_2] IMAGE_DATA=COLOUR:#FF0000;",
    );
    complete(&mut definitions).unwrap();
    let images: Vec<_> = definitions
        .images
        .iter()
        .map(|i| (i.name.as_str(), i.namespace, i.info.as_str()))
        .collect();
    assert_eq!(
        images,
        [
            ("DLIGHT_EXP", ImageNamespace::Graphic, ""),
            // has another namespace than the essential one
            ("CON_FONT_2", ImageNamespace::Texture, ""),
            ("FUZZ_MAP", ImageNamespace::Texture, "FUZZMAP8"),
            ("CON_FONT_2", ImageNamespace::Graphic, "CONFONT2"),
        ]
    );
}

#[test]
fn things_get_default_effects() {
    let text = "[A] [B] SPECIAL=SPECIAL; [C] BLOOD=A; RESPAWN_EFFECT=B;";
    let mut definitions = with(DefKind::Things, text);
    complete(&mut definitions).unwrap();
    let effects: Vec<_> = definitions.things[3..]
        .iter()
        .map(|thing| (thing.blood.as_str(), thing.respawn_effect.as_str()))
        .collect();
    assert_eq!(
        effects,
        [
            ("BLOOD", "RESPAWN_FLASH"),
            ("BLOOD", "ITEM_RESPAWN"),
            ("A", "B")
        ]
    );
}

#[test]
fn unknown_things_are_errors() {
    for (kind, text, entry) in [
        (DefKind::Things, "[A] DROPITEM=X;", "[A]  (things.ddf)"),
        (DefKind::Attacks, "[A] PUFF=X;", "[A]  (attacks.ddf)"),
        (
            DefKind::Attacks,
            "[A] SPAWNED_OBJECT=X;",
            "[A]  (attacks.ddf)",
        ),
        (
            DefKind::Lines,
            "[7] TELEOUT_EFFECTOBJ=X;",
            "[7]  (lines.ddf)",
        ),
    ] {
        let mut definitions = with(kind, text);
        let error = format!("Unknown thing type: X\nError occurred in entry: {entry}");
        assert_eq!(complete(&mut definitions), Err(error));
        // not with -lax
        CheckingDefCompletionService::new(true)
            .complete(&mut definitions)
            .unwrap();
    }
}

#[test]
fn the_default_effects_must_exist() {
    let mut definitions = load(&MINIMUM);
    apply(DefKind::Things, "[A]", Strictness::Strict, &mut definitions).unwrap();
    let error = complete(&mut definitions).unwrap_err();
    assert!(error.starts_with("Unknown thing type: BLOOD\n"), "{error}");
}

/// The state for `SPAWN_OBJECT_STATE`, for a thing with the states 0 to 3.
fn initial_state(text: &str) -> Result<Option<StateId>, String> {
    let thing = "[T] STATES(IDLE)=TROO:A:1:NORMAL:NOTHING, TROO:B:1:NORMAL:NOTHING, #REMOVE;
        STATES(PAIN)=TROO:C:1:NORMAL:NOTHING, TROO:D:1:NORMAL:NOTHING, #REMOVE;";
    let mut definitions = with(DefKind::Things, thing);
    let attack = format!("[A] SPAWNED_OBJECT=T; {text}");
    apply(
        DefKind::Attacks,
        &attack,
        Strictness::Strict,
        &mut definitions,
    )
    .unwrap();
    complete(&mut definitions)?;
    Ok(definitions.attacks[0].initial_state)
}

#[test]
fn the_initial_state_is_found_by_its_label() {
    assert_eq!(
        initial_state("SPAWN_OBJECT_STATE=PAIN;"),
        Ok(Some(StateId(2)))
    );
    assert_eq!(
        initial_state("SPAWN_OBJECT_STATE=PAIN:1;"),
        Ok(Some(StateId(2)))
    );
    assert_eq!(
        initial_state("SPAWN_OBJECT_STATE=PAIN:2;"),
        Ok(Some(StateId(3)))
    );
    assert_eq!(
        initial_state("SPAWN_OBJECT_STATE=PAIN:0;"),
        Ok(Some(StateId(2)))
    );
    let first_line = |text| {
        initial_state(text)
            .unwrap_err()
            .lines()
            .next()
            .unwrap()
            .to_owned()
    };
    assert_eq!(
        first_line("SPAWN_OBJECT_STATE=X;"),
        "Unknown label 'X' (object has no such frames)."
    );
    assert_eq!(
        first_line("SPAWN_OBJECT_STATE=:2;"),
        "Bad Director `:2' : Nothing after divide"
    );
    assert_eq!(
        first_line("SPAWN_OBJECT_STATE=PAIN:9;"),
        "Bad Director `PAIN:9' : there are not so many states"
    );
}

#[test]
fn the_standard_definitions_are_complete() {
    let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/doom");
    let service = service(
        FakeDefinitions(DefKind::Things, Vec::new()),
        Strictness::Strict,
    );
    let mut definitions = Definitions::default();
    for kind in DefKind::ALL {
        let text = std::fs::read(directory.join(kind.file_name())).unwrap();
        let file = service
            .parse(kind, &source(kind.file_name(), &text))
            .unwrap();
        service.apply(&file, &mut definitions).unwrap();
    }
    complete(&mut definitions).unwrap();
    assert!(
        definitions
            .attacks
            .iter()
            .any(|attack| attack.initial_state.is_some())
    );
}
