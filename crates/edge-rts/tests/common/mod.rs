//! Helpers used by several test files.
#![allow(dead_code)]

use edge_parse::domain::{ParserOptions, SourceText, Strictness};
use edge_rts::domain::{
    RadScriptBlock, RadScriptDefines, RadScriptError, RadScriptFile, RadScriptTrigger,
};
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
    let result = service(Vec::new(), strictness).parse(&source(text), &RadScriptDefines::default());
    result.map_err(|error| error.to_string())
}

/// The first line of the error in strict mode, where warnings are errors.
pub fn error(text: &str) -> String {
    let error = parse(text, Strictness::Strict).unwrap_err();
    error.lines().next().unwrap().to_owned()
}

/// Parses the lines of one trigger, which starts in line 3.
pub fn trigger(lines: &str) -> RadScriptTrigger {
    let text = format!("START_MAP E1M1\nRADIUS_TRIGGER 1 2 3\n{lines}\nEND_RADIUS_TRIGGER\nEND_MAP");
    match parse(&text, Strictness::Strict).unwrap().blocks.remove(0) {
        RadScriptBlock::Map(mut map) => map.triggers.remove(0),
        RadScriptBlock::ClearAll => panic!("not a map"),
    }
}

/// The parameters of a `TIP` command.
pub fn tip(parameters: &str) -> Vec<String> {
    trigger(&format!("TIP {parameters}")).commands.remove(0).parameters
}
