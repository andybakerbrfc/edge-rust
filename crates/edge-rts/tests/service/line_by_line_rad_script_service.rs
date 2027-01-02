//! Unit tests for `src/service/line_by_line_rad_script_service.rs`.

use std::path::Path;

use edge_core::domain::RadScriptAction;
use edge_parse::domain::{SourceText, Strictness};
use edge_rts::domain::RadScriptDefineStore;
use edge_rts::service::RadScriptService;

use crate::common::{definitions, service};

/// Loads the scripts.  Returns the map and radius of each trigger.
fn load(scripts: Vec<&'static str>) -> Vec<String> {
    let maps = service(scripts, Strictness::Strict).load(&definitions()).unwrap();
    let scripts = maps.iter().flat_map(|map| {
        map.scripts.iter().map(move |script| format!("{} {}", map.name, script.radius_x))
    });
    scripts.collect()
}

const E1M1: &str = "START_MAP E1M1\nRADIUS_TRIGGER 0 0 1\nEND_RADIUS_TRIGGER\nEND_MAP\n";
const E1M1_AGAIN: &str = "START_MAP e1m1\nRADIUS_TRIGGER 0 0 2\nEND_RADIUS_TRIGGER\nEND_MAP\n";
const ALL: &str = "START_MAP ALL\nRADIUS_TRIGGER 0 0 3\nEND_RADIUS_TRIGGER\nEND_MAP\n";

#[test]
fn later_scripts_replace_those_of_the_same_map() {
    assert_eq!(load(vec![E1M1, ALL, E1M1_AGAIN]), ["ALL 3", "E1M1 2"]);
}

#[test]
fn scripts_for_all_maps_are_added() {
    assert_eq!(load(vec![ALL, E1M1, ALL]), ["ALL 3", "E1M1 1", "ALL 3"]);
}

#[test]
fn clear_all_removes_everything_before_it() {
    assert_eq!(load(vec![E1M1, ALL, "#CLEARALL"]), Vec::<String>::new());
}

#[test]
fn each_wait_until_dead_has_its_own_tag() {
    let first = "START_MAP A\nRADIUS_TRIGGER 0 0 1\nWAIT_UNTIL_DEAD IMP\nWAIT_UNTIL_DEAD IMP\n\
                 END_RADIUS_TRIGGER\nEND_MAP\n";
    // the scripts which this one replaces have used two tags
    let second = "START_MAP A\nRADIUS_TRIGGER 0 0 1\nWAIT_UNTIL_DEAD IMP\n\
                  END_RADIUS_TRIGGER\nEND_MAP\n";
    let maps = service(vec![first, second], Strictness::Strict).load(&definitions()).unwrap();
    let [map] = maps.as_slice() else { panic!("{maps:?}") };
    let action = map.scripts[0].states[0].action.as_ref();
    let monsters = vec!["IMP".to_owned()];
    assert_eq!(action, Some(&RadScriptAction::WaitUntilDead { tag: 70002, monsters }));
}

#[test]
fn defines_are_kept_for_later_files() {
    let user = "START_MAP A\nRADIUS_TRIGGER 0 0 SIZE\nEND_RADIUS_TRIGGER\nEND_MAP";
    assert_eq!(load(vec!["#DEFINE SIZE 9", user]), ["A 9"]);
}

#[test]
fn the_standard_script_has_no_mistakes() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/doom/rscript.rts");
    let source = SourceText { name: "rscript.rts".to_owned(), text: std::fs::read(path).unwrap() };
    let service = service(Vec::new(), Strictness::Strict);
    let defines = RadScriptDefineStore::default();
    let file = service.parse(&source, &defines, &definitions()).unwrap();
    assert!(!file.blocks.is_empty());
}
