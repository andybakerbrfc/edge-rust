//! Helpers used by several test files.
#![allow(dead_code)]

use std::path::PathBuf;

use edge_core::domain::Definitions;
use edge_ddf::domain::{DefError, DefField, DefFile, DefKind};
use edge_ddf::port::InboundDefinitionPort;
use edge_ddf::service::{DefService, TokenisingDefService};
use edge_parse::domain::{ParserOptions, SourceText, Strictness};

pub fn source(name: &str, text: &[u8]) -> SourceText {
    SourceText { name: name.to_owned(), text: text.to_vec() }
}

/// Definitions in memory, all of one kind.
pub struct FakeDefinitions(pub DefKind, pub Vec<SourceText>);

impl InboundDefinitionPort for FakeDefinitions {
    fn sources(&self, kind: DefKind) -> Result<Vec<SourceText>, DefError> {
        Ok(if kind == self.0 { self.1.clone() } else { Vec::new() })
    }
}

/// A service for version 1.35 with these definitions.
pub fn service(definitions: FakeDefinitions, strictness: Strictness) -> TokenisingDefService {
    let options = ParserOptions { engine_version: 135, strictness };
    TokenisingDefService::new(Box::new(definitions), options)
}

pub fn parse(text: &str, strictness: Strictness) -> Result<DefFile, String> {
    let service = service(FakeDefinitions(DefKind::Things, Vec::new()), strictness);
    let result = service.parse(DefKind::Things, &source("DDFTHING", text.as_bytes()));
    result.map_err(|error| error.to_string())
}

/// Parses the fields of an entry.  Returns `NAME=value|value`.
pub fn fields(text: &str) -> Vec<String> {
    let file = parse(&format!("<THINGS>\n[X]\n{text}"), Strictness::Silent).unwrap();
    let field = |field: &DefField| {
        let values: Vec<&str> = field.values.iter().map(|value| value.text.as_str()).collect();
        format!("{}={}", field.name, values.join("|"))
    };
    file.entries[0].fields.iter().map(field).collect()
}

/// The first line of the error in strict mode, where warnings are errors.
pub fn error(text: &str) -> String {
    let error = parse(text, Strictness::Strict).unwrap_err();
    error.lines().next().unwrap().to_owned()
}

/// Changes the definitions as described in a text without its marker.
pub fn apply(
    kind: DefKind,
    text: &str,
    strictness: Strictness,
    definitions: &mut Definitions,
) -> Result<(), String> {
    let service = service(FakeDefinitions(kind, Vec::new()), strictness);
    let text = format!("<{}>\n{text}", kind.marker());
    let file = service.parse(kind, &source("TEST", text.as_bytes()));
    file.and_then(|file| service.apply(&file, definitions)).map_err(|error| error.to_string())
}

/// Definitions with the sounds `P` and `Q`.
pub fn with_sounds() -> Definitions {
    let mut definitions = Definitions::default();
    let text = "[P] LUMP_NAME=P; [Q] LUMP_NAME=Q;";
    apply(DefKind::Sounds, text, Strictness::Strict, &mut definitions).unwrap();
    definitions
}

/// Definitions with the sounds `P` and `Q`, and those of several texts.  Warnings are
/// ignored.
pub fn load(texts: &[(DefKind, &str)]) -> Definitions {
    let mut definitions = with_sounds();
    for &(kind, text) in texts {
        apply(kind, text, Strictness::Silent, &mut definitions).unwrap();
    }
    definitions
}

/// The first line of the error in strict mode, where warnings are errors.
pub fn apply_error(kind: DefKind, text: &str) -> String {
    let error = apply(kind, text, Strictness::Strict, &mut with_sounds()).unwrap_err();
    error.lines().next().unwrap().to_owned()
}

/// A directory which is deleted at the end of the test.
pub struct TempDir(pub PathBuf);

impl TempDir {
    /// Each test needs its own `name`.
    pub fn new(name: &str) -> TempDir {
        let path = std::env::temp_dir().join(format!("edge-ddf-{}-{name}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}
