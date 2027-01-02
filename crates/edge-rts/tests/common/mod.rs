//! Helpers used by several test files.
#![allow(dead_code)]

use edge_core::domain::{Definitions, RadScript, RadScriptAction, Sound, Weapon};
use edge_parse::domain::{ParserOptions, SourceText, Strictness};
use edge_rts::domain::{RadScriptBlock, RadScriptDefineStore, RadScriptError, RadScriptFile};
use edge_rts::port::InboundScriptPort;
use edge_rts::service::{LineByLineRadScriptService, RadScriptService};

/// Scripts in memory.
pub struct FakeScripts(pub Vec<&'static str>);

impl InboundScriptPort for FakeScripts {
    fn sources(&self) -> Result<Vec<SourceText>, RadScriptError> {
        Ok(self.0.iter().map(|text| source(text)).collect())
    }
}

pub fn source(text: &str) -> SourceText {
    SourceText { name: "RSCRIPT LUMP".to_owned(), text: text.as_bytes().to_vec() }
}

/// A service for version 1.35 with these scripts.
pub fn service(scripts: Vec<&'static str>, strictness: Strictness) -> LineByLineRadScriptService {
    let options = ParserOptions { engine_version: 135, strictness };
    LineByLineRadScriptService::new(Box::new(FakeScripts(scripts)), options)
}

pub fn parse(text: &str, strictness: Strictness) -> Result<RadScriptFile, String> {
    let service = service(Vec::new(), strictness);
    let result = service.parse(&source(text), &RadScriptDefineStore::default(), &definitions());
    result.map_err(|error| error.to_string())
}

/// The first line of the error in strict mode, where warnings are errors.
pub fn error(text: &str) -> String {
    let error = parse(text, Strictness::Strict).unwrap_err();
    error.lines().next().unwrap().to_owned()
}

fn in_trigger(lines: &str) -> String {
    let start = "START_MAP E1M1\nRADIUS_TRIGGER 1 2 3";
    format!("{start}\n{lines}\nEND_RADIUS_TRIGGER\nEND_MAP")
}

/// Parses the lines of one trigger, which starts in line 3.
pub fn trigger(lines: &str) -> RadScript {
    match parse(&in_trigger(lines), Strictness::Strict).unwrap().blocks.remove(0) {
        RadScriptBlock::Map(mut map) => map.scripts.remove(0),
        RadScriptBlock::ClearAll => panic!("not a map"),
    }
}

/// The first line of the error in the lines of one trigger.
pub fn trigger_error(lines: &str) -> String {
    error(&in_trigger(lines))
}

/// The only action of one trigger.
pub fn action(line: &str) -> RadScriptAction {
    trigger(line).states.remove(0).action.unwrap()
}

/// Returns the parameters, which must be names.  There can be ten.
pub fn words(parameters: &str) -> Vec<String> {
    match action(&format!("WAIT_UNTIL_DEAD {parameters}")) {
        RadScriptAction::WaitUntilDead { monsters, .. } => monsters,
        other => panic!("{other:?}"),
    }
}

/// The sounds `P` and `Q`, and the weapon `SHOTGUN`.
pub fn definitions() -> Definitions {
    Definitions {
        sounds: vec![Sound::new("P".to_owned()), Sound::new("Q".to_owned())],
        weapons: vec![Weapon::new("SHOTGUN".to_owned())],
        ..Definitions::default()
    }
}
