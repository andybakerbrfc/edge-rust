use edge_parse::domain::{ParserOptions, SourceProblem, SourceText, leading_float};

use crate::domain::{
    RadScriptBlock, RadScriptCommand, RadScriptDefines, RadScriptFile, RadScriptMap,
    RadScriptShape, RadScriptTrigger,
};
use crate::service::command_table::{CommandRule, Place, find_command};
use crate::service::line_reader::LineReader;
use crate::service::tokens::split_tokens;

/// Reads one script.
pub struct RadScriptParser<'a> {
    source: &'a SourceText,
    options: ParserOptions,

    /// The first line of the command, if several were joined.
    line: u32,
    line_text: String,

    // Determine whether the code blocks are started and terminated.
    map: Option<RadScriptMap>,
    trigger: Option<RadScriptTrigger>,
    /// For checking when #VERSION is used
    has_start_map: bool,

    file: RadScriptFile,
}

impl<'a> RadScriptParser<'a> {
    pub fn new(
        source: &'a SourceText,
        options: ParserOptions,
        defines: RadScriptDefines,
    ) -> RadScriptParser<'a> {
        RadScriptParser {
            source,
            options,
            line: 1,
            line_text: String::new(),
            map: None,
            trigger: None,
            has_start_map: false,
            file: RadScriptFile { defines, blocks: Vec::new() },
        }
    }

    /// -ACB- 1998/07/10 Renamed function and used I_Print for functions,
    ///                  Version displayed at all times.
    pub fn run(mut self) -> Result<RadScriptFile, SourceProblem> {
        let mut lines = LineReader::new(&self.source.text);
        while let Some(line) = lines.next_line() {
            let Ok(line) = line else {
                let message = format!("RTS script: line {} too long !!", self.line);
                return Err(self.problem(message));
            };
            self.line_text = SourceText::decode(&line.text);
            self.parse_line(&line.text)?;
            self.line_text.clear();
            self.line += line.line_count;
        }

        if self.trigger.is_some() {
            return Err(self.problem("RADIUS_TRIGGER: block not terminated !"));
        }
        if self.map.is_some() {
            return Err(self.problem("START_MAP: block not terminated !"));
        }
        Ok(self.file)
    }

    /// Primitive Parser
    fn parse_line(&mut self, line: &[u8]) -> Result<(), SourceProblem> {
        let mut pars = split_tokens(line).map_err(|message| self.problem(message))?;
        // -AJA- 2000/01/02: Moved #define handling to here.
        for par in &mut pars {
            if let Some(value) = self.file.defines.find(par) {
                *par = value.to_owned();
            }
        }
        let Some(written) = pars.first().cloned() else {
            return Ok(());
        };
        let Some(rule) = find_command(&written) else {
            return self.tolerate(format!("Unknown primitive: {written}"));
        };

        self.check_place(&rule, &written)?;

        // check number of parameters.  Too many is live-with-able, but
        // not enough is fatal.
        if pars.len() < rule.min_pars {
            return Err(self.problem(format!("{}: Not enough parameters.", rule.name)));
        }
        if pars.len() > rule.max_pars {
            self.tolerate(format!("{}: Too many parameters.", rule.name))?;
        }

        pars.remove(0);
        self.run_command(rule.name, &written, pars)
    }

    fn check_place(&self, rule: &CommandRule, written: &str) -> Result<(), SourceProblem> {
        let area = if self.trigger.is_some() {
            "trigger area"
        } else if self.map.is_some() {
            "map area"
        } else {
            "outer area"
        };
        let needed = match rule.place {
            Place::Anywhere => return Ok(()),
            Place::OutsideMap => "outer area",
            Place::Trigger => "trigger area",
        };
        if area == needed {
            return Ok(());
        }
        Err(self.problem(format!(
            "RTS command '{written}' used in wrong place (found in {area}, should be in {needed})."
        )))
    }

    fn run_command(
        &mut self,
        name: &'static str,
        written: &str,
        pars: Vec<String>,
    ) -> Result<(), SourceProblem> {
        match name {
            "#DEFINE" => self.file.defines.add(pars[0].clone(), pars[1].clone()),
            "#VERSION" => self.check_version(&pars[0])?,
            "#CLEARALL" => self.file.blocks.push(RadScriptBlock::ClearAll),
            "START_MAP" => {
                if self.map.is_some() {
                    return Err(self.missing_end(written, "END_MAP"));
                }
                let name = pars[0].to_ascii_uppercase();
                self.map = Some(RadScriptMap { name, triggers: Vec::new() });
                self.has_start_map = true;
            }
            "RADIUS_TRIGGER" => self.start_trigger(RadScriptShape::Radius, written, pars)?,
            "RECT_TRIGGER" => self.start_trigger(RadScriptShape::Rect, written, pars)?,
            "END_RADIUS_TRIGGER" => {
                let (Some(map), Some(trigger)) = (&mut self.map, self.trigger.take()) else {
                    return Err(self.missing_start(written, "RADIUS_TRIGGER"));
                };
                map.triggers.push(trigger);
            }
            "END_MAP" => {
                if self.trigger.is_some() {
                    return Err(self.missing_end(written, "END_RADIUS_TRIGGER"));
                }
                let Some(map) = self.map.take() else {
                    return Err(self.missing_start(written, "START_MAP"));
                };
                self.file.blocks.push(RadScriptBlock::Map(map));
            }
            _ => {
                let line = self.line;
                let trigger = self.trigger.as_mut().expect("checked by check_place");
                trigger.commands.push(RadScriptCommand { name, parameters: pars, line });
            }
        }
        Ok(())
    }

    /// RadiusTrigger <x> <y> <radius>
    /// RadiusTrigger <x> <y> <radius> <low z> <high z>
    ///
    /// RectTrigger <x1> <y1> <x2> <y2>
    /// RectTrigger <x1> <y1> <x2> <y2> <z1> <z2>
    ///
    /// -AJA- 1999/09/12: Reworked for having Z-restricted triggers.
    fn start_trigger(
        &mut self,
        shape: RadScriptShape,
        written: &str,
        parameters: Vec<String>,
    ) -> Result<(), SourceProblem> {
        if self.trigger.is_some() {
            return Err(self.missing_end(written, "END_RADIUS_TRIGGER"));
        }
        if self.map.is_none() {
            return Err(self.missing_start(written, "START_MAP"));
        }
        // only one of the two heights
        let wrong = match shape {
            RadScriptShape::Radius => 4,
            RadScriptShape::Rect => 5,
        };
        if parameters.len() == wrong {
            return Err(self.problem(format!("{written}: Wrong number of parameters.")));
        }
        self.trigger =
            Some(RadScriptTrigger { shape, parameters, line: self.line, commands: Vec::new() });
        Ok(())
    }

    /// #VERSION <vers>
    fn check_version(&self, text: &str) -> Result<(), SourceProblem> {
        if self.has_start_map {
            return Err(self.problem("The #VERSION directive must appear before all scripts."));
        }
        if text.contains('%') {
            return Err(self.problem(format!("Parameter '{text}' should not be a percentage.")));
        }
        let Some(version) = leading_float(text) else {
            return Err(self.problem(format!("Parameter '{text}' is not of numeric type.")));
        };
        if !(0.99..=9.99).contains(&version) {
            return Err(self.problem("Illegal #VERSION number."));
        }
        if (version * 100.0 + 0.5) as u32 > self.options.engine_version {
            return Err(self.problem("This version of EDGE cannot handle this RTS script"));
        }
        Ok(())
    }

    fn missing_end(&self, written: &str, end: &str) -> SourceProblem {
        self.problem(format!("{written} found, but previous {end} missing !"))
    }

    fn missing_start(&self, written: &str, start: &str) -> SourceProblem {
        self.problem(format!("{written} found, but without any {start} !"))
    }

    fn problem(&self, message: impl Into<String>) -> SourceProblem {
        SourceProblem {
            message: message.into(),
            source: self.source.name.clone(),
            line: self.line,
            entry: None,
            line_text: Some(self.line_text.clone()).filter(|text| !text.is_empty()),
        }
    }

    fn tolerate(&self, message: impl Into<String>) -> Result<(), SourceProblem> {
        self.options.strictness.tolerate(self.problem(message))
    }
}
