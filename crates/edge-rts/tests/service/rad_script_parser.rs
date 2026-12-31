//! Unit tests for `src/service/rad_script_parser.rs`.

use edge_parse::domain::Strictness;
use edge_rts::domain::{RadScriptBlock, RadScriptShape};

use crate::common::{error, parse, tip, trigger};

#[test]
fn reads_maps_triggers_and_commands() {
    let text = "START_MAP e1m1\nRECT_TRIGGER 1 2 3 4\nNAME x\nEND_RADIUS_TRIGGER\nEND_MAP\n#CLEARALL";
    let file = parse(text, Strictness::Strict).unwrap();
    let [RadScriptBlock::Map(map), RadScriptBlock::ClearAll] = &file.blocks[..] else {
        panic!("{file:?}");
    };
    assert_eq!(map.name, "E1M1");
    let trigger = &map.triggers[0];
    assert_eq!((trigger.shape, trigger.line), (RadScriptShape::Rect, 2));
    assert_eq!(trigger.parameters, ["1", "2", "3", "4"]);
    assert_eq!((trigger.commands[0].name, trigger.commands[0].line), ("NAME", 3));
}

#[test]
fn defines_replace_parameters() {
    let commands = trigger("#DEFINE Time 5T\nWAIT time").commands;
    assert_eq!(commands[0].parameters, ["5T"]);
    assert_eq!(tip("time"), ["time"]);
}

#[test]
fn changing_a_define_has_no_effect() {
    // As in the C++ code, `A` is replaced in the second #DEFINE too.
    let commands = trigger("#DEFINE A 1\n#DEFINE A 2\nWAIT A").commands;
    assert_eq!(commands[0].parameters, ["1"]);
}

#[test]
fn blocks_must_match() {
    for (text, expected) in [
        ("END_MAP", "END_MAP found, but without any START_MAP !"),
        ("START_MAP A", "START_MAP: block not terminated !"),
        ("START_MAP A\nSTART_MAP B", "START_MAP found, but previous END_MAP missing !"),
        ("RADIUS_TRIGGER 1 2 3", "RADIUS_TRIGGER found, but without any START_MAP !"),
        ("START_MAP A\nRADIUS_TRIGGER 1 2 3", "RADIUS_TRIGGER: block not terminated !"),
        (
            "START_MAP A\nRADIUS_TRIGGER 1 2 3\nEND_MAP",
            "END_MAP found, but previous END_RADIUS_TRIGGER missing !",
        ),
        (
            "START_MAP A\nEND_RADIUS_TRIGGER",
            "END_RADIUS_TRIGGER found, but without any RADIUS_TRIGGER !",
        ),
    ] {
        assert_eq!(error(text), expected, "{text}");
    }
}

#[test]
fn the_number_of_parameters_is_checked() {
    let radius = "RADIUS_TRIGGER: Wrong number of parameters.";
    assert_eq!(error("START_MAP"), "START_MAP: Not enough parameters.");
    assert_eq!(error("START_MAP A\nRADIUS_TRIGGER 1 2 3 4"), radius);
    // too many are only a warning
    assert_eq!(error("START_MAP A B"), "START_MAP: Too many parameters.");
    assert!(parse("START_MAP A B\nEND_MAP", Strictness::Silent).is_ok());
}

#[test]
fn unknown_commands_are_skipped() {
    assert_eq!(error("BOGUS 1"), "Unknown primitive: BOGUS");
    assert!(parse("BOGUS 1", Strictness::Silent).unwrap().blocks.is_empty());
}

#[test]
fn versions_are_checked() {
    assert!(parse("#VERSION 1.35x", Strictness::Strict).is_ok());
    let too_new = "This version of EDGE cannot handle this RTS script";
    assert_eq!(error("#VERSION 1.36"), too_new);
    assert_eq!(error("#VERSION 0.5"), "Illegal #VERSION number.");
    assert_eq!(error("#VERSION 5%"), "Parameter '5%' should not be a percentage.");
    assert_eq!(error("#VERSION 1.3ex"), "Parameter '1.3ex' is not of numeric type.");
    assert_eq!(
        error("START_MAP A\nEND_MAP\n#VERSION 1.3"),
        "The #VERSION directive must appear before all scripts."
    );
}

#[test]
fn an_error_says_where_it_is() {
    let error = parse("\nEND_MAP // x", Strictness::Warn).unwrap_err();
    assert_eq!(
        error,
        "END_MAP found, but without any START_MAP !\n\
         Error occurred near line 2 of RSCRIPT LUMP\n\
         Line contents: END_MAP // x"
    );
}
