use edge_core::domain::{Definitions, RadScriptAction, RadScriptMap};
use edge_parse::domain::{ParserOptions, SourceText, same_name};

use crate::domain::{RadScriptBlock, RadScriptDefineStore, RadScriptError, RadScriptFile};
use crate::port::InboundScriptPort;
use crate::service::RadScriptService;
use crate::service::rad_script_parser::RadScriptParser;

/// The tag of the first `WAIT_UNTIL_DEAD`.
const FIRST_WAIT_TAG: i32 = 70000;

/// Each line is one command, so the text is read line by line.
pub struct LineByLineRadScriptService {
    scripts: Box<dyn InboundScriptPort>,
    options: ParserOptions,
}

impl LineByLineRadScriptService {
    pub fn new(
        scripts: Box<dyn InboundScriptPort>,
        options: ParserOptions,
    ) -> LineByLineRadScriptService {
        LineByLineRadScriptService { scripts, options }
    }
}

impl RadScriptService for LineByLineRadScriptService {
    fn load(&self, definitions: &Definitions) -> Result<Vec<RadScriptMap>, RadScriptError> {
        let mut defines = RadScriptDefineStore::default();
        let mut maps: Vec<RadScriptMap> = Vec::new();
        let mut wait_tag = FIRST_WAIT_TAG;
        for source in self.scripts.sources()? {
            let file = self.parse(&source, &defines, definitions)?;
            defines = file.defines;
            for block in file.blocks {
                match block {
                    RadScriptBlock::ClearAll => maps.clear(),
                    RadScriptBlock::Map(mut map) => {
                        set_wait_tags(&mut map, &mut wait_tag);
                        // the "ALL" keyword is not a valid map name
                        if !same_name(&map.name, "ALL") {
                            maps.retain(|old| old.name != map.name);
                        }
                        maps.push(map);
                    }
                }
            }
        }
        Ok(maps)
    }

    fn parse(
        &self,
        source: &SourceText,
        defines: &RadScriptDefineStore,
        definitions: &Definitions,
    ) -> Result<RadScriptFile, RadScriptError> {
        let defines = defines.clone();
        Ok(RadScriptParser::new(source, self.options, defines, definitions).run()?)
    }
}

/// Gives each `WAIT_UNTIL_DEAD` the next tag.
fn set_wait_tags(map: &mut RadScriptMap, next_tag: &mut i32) {
    let states = map.scripts.iter_mut().flat_map(|script| &mut script.states);
    for action in states.filter_map(|state| state.action.as_mut()) {
        if let RadScriptAction::WaitUntilDead { tag, .. } = action {
            *tag = *next_tag;
            *next_tag += 1;
        }
    }
}
