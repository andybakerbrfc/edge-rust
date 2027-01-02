//! Unit tests for `src/service/action_reader.rs`.

use edge_core::domain::{
    AmmoKind, Angle, ArmourKind, Benefit, BenefitKind, ChangeTexture, RadScriptAction, ScriptHeight,
    ScriptReference, SectorReference, SpawnThing, TexturePart, ThingReference, Tip, TipContent,
    TipProperties, WhenAppear,
};
use edge_parse::domain::Strictness;
use edge_rts::domain::RadScriptBlock;

use crate::common::{action, parse, trigger, trigger_error};

fn name(text: &str) -> String {
    text.to_owned()
}

#[test]
fn a_tip_is_a_text_a_reference_or_a_graphic() {
    let tip = |content, display_time, play_sound| {
        RadScriptAction::Tip(Tip { content, display_time, play_sound })
    };
    let text = TipContent::Text(name("a\nb"));
    assert_eq!(action("TIP \"a\\nb\""), tip(text, 105, false));
    assert_eq!(action("TIP_LDF Foo 1 TRUE"), tip(TipContent::Ldf(name("Foo")), 35, true));
    let graphic = TipContent::Graphic { name: name("X"), scale: 2.5 };
    assert_eq!(action("TIP_GRAPHIC X 1 0 2.5"), tip(graphic, 35, false));
    assert_eq!(trigger_error("TIP a"), "Needed string for TIP command.");
    let message = "TIP: scale value only works with TIP_GRAPHIC.";
    assert_eq!(trigger_error("TIP \"a\" 1 0 2.5"), message);
}

#[test]
fn a_tip_has_properties() {
    let old = TipProperties::default;
    for (line, expected) in [
        ("TIP_SLOT 1", TipProperties { slot: Some(0), ..old() }),
        (
            "TIP_SET_POS 50% 120% 3T",
            TipProperties { x: Some(0.5), y: Some(1.2), time: 3, ..old() },
        ),
        ("TIP_SET_COLOUR RED", TipProperties { colour: Some(name("RED")), ..old() }),
        ("TIP_SET_TRANS 50%", TipProperties { translucency: Some(0.5), ..old() }),
        ("TIP_SET_ALIGN LEFT", TipProperties { left_aligned: Some(true), ..old() }),
        ("TIP_SET_ALIGN CENTRE", TipProperties { left_aligned: Some(false), ..old() }),
    ] {
        assert_eq!(action(line), RadScriptAction::TipProperties(expected), "{line}");
    }
    assert_eq!(trigger_error("TIP_SLOT 46"), "Bad tip slot '46' -- must be between 1-45");
}

/// What `SPAWNTHING IMP` does, with other parameters.
fn spawn(parameters: &str) -> SpawnThing {
    match action(&format!("SPAWNTHING IMP {parameters}")) {
        RadScriptAction::SpawnThing(spawn) => spawn,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_thing_is_spawned_at_the_place_of_the_script() {
    let expected = SpawnThing {
        thing: ThingReference::Name(name("IMP")),
        x: 1.0,
        y: 2.0,
        z: ScriptHeight::Floor,
        angle: Angle::ZERO,
        slope: 0.0,
        tag: 0,
        appear: WhenAppear::ALWAYS,
        ambush: false,
        spawn_effect: false,
    };
    assert_eq!(spawn(""), expected);
    assert_eq!(spawn("90"), SpawnThing { angle: Angle::QUARTER, ..expected.clone() });
    assert_eq!(spawn("5 6"), SpawnThing { x: 5.0, y: 6.0, ..expected.clone() });
    let angle = Angle::QUARTER;
    let (x, y, z) = (5.0, 6.0, ScriptHeight::At(7.0));
    let full = SpawnThing { x, y, z, angle, slope: 2.0, ..expected };
    assert_eq!(spawn("5 6 90 7 90"), full);
    // Larger angles are in 1/65536 of a turn.
    assert_eq!(spawn("5 6 16384 7 90"), full);
}

#[test]
fn a_thing_can_have_keywords() {
    let found = spawn("90 X=8 tag=3 WHEN=1:SP Z=-2147483648");
    assert_eq!((found.x, found.tag, found.angle), (8.0, 3, Angle::QUARTER));
    assert_eq!((found.z, found.appear.bits()), (ScriptHeight::Floor, 0x101));
    let message = "SPAWN_THING: unknown keyword parameter: FOO=1";
    assert_eq!(trigger_error("SPAWNTHING IMP FOO=1"), message);
}

#[test]
fn a_script_with_a_height_spawns_at_its_lowest_point() {
    let text = "START_MAP A\nRADIUS_TRIGGER 0 0 1 10 20\nSPAWNTHING 1\nPLAYSOUND P
        END_RADIUS_TRIGGER\nEND_MAP";
    let mut file = parse(text, Strictness::Strict).unwrap();
    let RadScriptBlock::Map(map) = file.blocks.remove(0) else { panic!() };
    let [spawn, sound] = map.scripts[0].states.as_slice() else { panic!() };
    let Some(RadScriptAction::SpawnThing(spawn)) = &spawn.action else { panic!() };
    assert_eq!(spawn.z, ScriptHeight::At(10.0));
    let Some(RadScriptAction::PlaySound { z, .. }) = &sound.action else { panic!() };
    assert_eq!(z, &ScriptHeight::At(15.0));
}

#[test]
fn sounds_must_exist() {
    let sound = |sound, x, y, z, boss_man| RadScriptAction::PlaySound { sound, x, y, z, boss_man };
    let floor = ScriptHeight::Floor;
    assert_eq!(action("PLAYSOUND P"), sound(Some(name("P")), 1.0, 2.0, floor, false));
    let expected = sound(None, 5.0, 6.0, ScriptHeight::At(7.0), true);
    assert_eq!(action("PLAYSOUND_BOSSMAN NULL 5 6 7"), expected);
    assert_eq!(trigger_error("PLAYSOUND X"), "Unknown SFX: 'X'");
    assert_eq!(trigger_error("PLAYSOUND P 5"), "PLAYSOUND: Wrong number of parameters.");
}

#[test]
fn players_get_health_armour_and_benefits() {
    let health = RadScriptAction::HealPlayers { amount: 5.0, limit: 200.0 };
    assert_eq!(action("HEALPLAYER 5"), health);
    let armour = RadScriptAction::ArmourPlayers { kind: ArmourKind::Red, amount: 5.0, limit: 9.0 };
    assert_eq!(action("GIVEARMOUR RED 5 9"), armour);
    let benefit = Benefit { kind: BenefitKind::Ammo(AmmoKind::Cell), amount: 5.0, limit: 5.0 };
    let expected = RadScriptAction::BenefitPlayers { benefit: Some(benefit), lose: true };
    assert_eq!(action("LOSE_BENEFIT CELLS(5)"), expected);

    assert_eq!(trigger_error("HEALPLAYER 5 201"), "Health limit out of range: 201.0");
    assert_eq!(trigger_error("GIVEARMOUR RED 9 5"), "Armour value out of range: 9.0");
    assert_eq!(trigger_error("GIVEARMOUR X 9"), "Unknown armour type: X");
}

#[test]
fn all_things_can_be_meant() {
    let thing = ThingReference::Any;
    let expected = RadScriptAction::DamageMonsters { thing, tag: 0, amount: 5.0 };
    assert_eq!(action("DAMAGE_MONSTERS any 5"), expected);
    assert_eq!(action("DAMAGE_MONSTERS -1 5"), expected);
    let RadScriptAction::ThingEvent { tag, label, .. } = action("THING_EVENT IMP DEATH:2 TAG=7")
    else {
        panic!()
    };
    assert_eq!((tag, label.label.as_str(), label.offset), (7, "DEATH", 1));
    let message = "THING_EVENT: Bad keyword parameter: 7";
    assert_eq!(trigger_error("THING_EVENT IMP DEATH 7"), message);
}

/// Number 9 in `docs/observed-bugs.md`.
#[test]
fn the_tag_of_damaged_monsters_gives_a_warning() {
    let message = "DAMAGE_MONSTERS: Too many parameters.";
    assert_eq!(trigger_error("DAMAGE_MONSTERS IMP 5 TAG=7"), message);
}

#[test]
fn levels_can_be_changed() {
    let skill = RadScriptAction::Skill { skill: 2, respawn: true, fast_monsters: false };
    assert_eq!(action("SKILL 3 TRUE 0"), skill);
    let map = || name("E1M2");
    assert_eq!(
        action("GOTOMAP E1M2 SKIP_ALL"),
        RadScriptAction::GotoMap { map: map(), skip_all: true }
    );
    assert_eq!(action("HUB_EXIT E1M2 5"), RadScriptAction::HubExit { map: map(), tag: 5 });
    assert_eq!(action("EXITLEVEL"), RadScriptAction::ExitLevel { tics: 10, secret: false });
    assert_eq!(action("SECRETEXIT 2T"), RadScriptAction::ExitLevel { tics: 2, secret: true });
    let message = "Bad boolean value (should be TRUE or FALSE): X";
    assert_eq!(trigger_error("SKILL 3 X 0"), message);
}

#[test]
fn sectors_have_tags_or_numbers() {
    let tag = SectorReference::Tag(5);
    let (sector, value) = (tag, 8.0);
    let expected =
        RadScriptAction::MoveSector { sector, is_ceiling: true, relative: false, value };
    assert_eq!(action("MOVE_SECTOR 5 8 CEILING ABSOLUTE"), expected);
    let sector = SectorReference::Number(0);
    let expected =
        RadScriptAction::MoveSector { sector, is_ceiling: false, relative: true, value };
    assert_eq!(action("SECTORV 0 8 FLOOR"), expected);
    // This one says whether it is the floor.
    assert_eq!(action("SECTORV 0 8 TRUE"), expected);
    let expected = RadScriptAction::LightSector { sector: tag, relative: true, value };
    assert_eq!(action("LIGHT_SECTOR 5 8"), expected);
    assert_eq!(trigger_error("LIGHT_SECTOR 0 8"), "LIGHT_SECTOR: Invalid tag number: 0");
    let message = "LIGHT_SECTOR: expected 'ABSOLUTE' but got 'X'.";
    assert_eq!(trigger_error("LIGHT_SECTOR 5 8 X"), message);
}

#[test]
fn scripts_have_names_or_tags() {
    let script = ScriptReference::Name(name("a"));
    assert_eq!(action("ENABLE_SCRIPT a"), RadScriptAction::EnableScript { script, disable: false });
    let script = ScriptReference::Tag(5);
    assert_eq!(action("DISABLE_TAGGED 5"), RadScriptAction::EnableScript { script, disable: true });
    assert_eq!(trigger_error("DISABLE_TAGGED 0"), "Bad tag value: 0");
}

#[test]
fn retrigger_needs_an_independent_script() {
    let states = trigger("TAGGED_INDEPENDENT\nRETRIGGER").states;
    assert_eq!(states[0].action, Some(RadScriptAction::Retrigger));
    let message = "RETRIGGER can only be used with TAGGED_INDEPENDENT.";
    assert_eq!(trigger_error("RETRIGGER\nTAGGED_INDEPENDENT"), message);
}

#[test]
fn textures_have_parts_and_short_names() {
    let (what, texture) = (TexturePart::LeftUpper, name("ABCDEFGH"));
    let expected = ChangeTexture { what, texture, tag: 5, subtag: 6 };
    let found = action("CHANGE_TEX LEFT_UPPER ABCDEFGH 5 6");
    assert_eq!(found, RadScriptAction::ChangeTexture(expected));
    let message = "CHANGE_TEX: Texture name too long: ABCDEFGHI";
    assert_eq!(trigger_error("CHANGE_TEX SKY ABCDEFGHI"), message);
    assert_eq!(trigger_error("CHANGE_TEX X A"), "Unknown ChangeTex type 'X'");
}

#[test]
fn menus_have_nine_options() {
    let (title, options) = (name("a b"), vec![name("c")]);
    let menu = RadScriptAction::ShowMenu { use_ldf: false, title, options };
    assert_eq!(action("SHOW_MENU \"a b\" c"), menu);
    let message = "SHOW_MENU: too many option strings (limit is 9)";
    assert_eq!(trigger_error("SHOW_MENU t 1 2 3 4 5 6 7 8 9 10"), message);

    let labels = vec![name("a"), name("b")];
    assert_eq!(action("JUMP_ON MENU a b"), RadScriptAction::JumpOn { labels });
    let message = "JUMP_ON: Unknown variable 'X' (should be MENU)";
    assert_eq!(trigger_error("JUMP_ON X a"), message);
}
