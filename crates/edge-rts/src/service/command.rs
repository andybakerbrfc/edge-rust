use edge_core::domain::{Definitions, LabelOffset, ThingReference, WhenAppear};
use edge_parse::domain::{
    SourceProblem, Strictness, leading_float, leading_integer, read_when_appear, same_name,
    to_integer,
};
use log::warn;

const TICRATE: f32 = 35.0;

/// One line of a script, without defines.  Turns its parameters into numbers and
/// names, and reports mistakes.
pub struct Command<'a> {
    /// The usual spelling, such as `TIP_SET_POS`.
    pub name: &'static str,
    /// The spelling in the script.
    pub written: &'a str,
    /// Texts still have their quotes, and expressions their brackets.
    pub parameters: &'a [String],
    /// Everything which the DDF files defined.
    pub definitions: &'a Definitions,
    pub strictness: Strictness,
    /// A mistake without its message.
    pub place: SourceProblem,
}

impl Command<'_> {
    pub fn problem(&self, message: impl Into<String>) -> SourceProblem {
        SourceProblem { message: message.into(), ..self.place.clone() }
    }

    /// Reports a mistake which can be ignored.
    pub fn tolerate(&self, message: impl Into<String>) -> Result<(), SourceProblem> {
        self.strictness.tolerate(self.problem(message))
    }

    /// An optional parameter.
    pub fn get(&self, index: usize) -> Option<&str> {
        self.parameters.get(index).map(String::as_str)
    }

    /// `RAD_CheckForInt`
    pub fn integer(&self, text: &str) -> Result<i32, SourceProblem> {
        self.check_no_percentage(text)?;
        // Accomodate for "-" as you could have -5 or something like that.
        let digits = text.strip_prefix('-').unwrap_or(text);
        // Is the value an integer?  As in C++, no digits at all are 0.
        if !digits.bytes().all(|c| c.is_ascii_digit()) {
            return Err(self.problem(format!("Parameter '{text}' is not of numeric type.")));
        }
        Ok(leading_integer(text, 10))
    }

    /// `RAD_CheckForFloat`
    pub fn float(&self, text: &str) -> Result<f32, SourceProblem> {
        self.check_no_percentage(text)?;
        let message = || self.problem(format!("Parameter '{text}' is not of numeric type."));
        leading_float(text).ok_or_else(message)
    }

    fn check_no_percentage(&self, text: &str) -> Result<(), SourceProblem> {
        if text.contains('%') {
            return Err(self.problem(format!("Parameter '{text}' should not be a percentage.")));
        }
        Ok(())
    }

    /// Reads percentages (0%..100%).  The result is from 0 to 1
    /// (`RAD_CheckForPercent`).
    pub fn percent(&self, text: &str) -> Result<f32, SourceProblem> {
        let value = self.float(self.percentage(text)?)?;
        if value > 100.0 {
            return Err(self.problem(format!("Percentage out of range: {text}")));
        }
        Ok(value / 100.0)
    }

    /// Like the above routine, but don't limit to 0..100%.
    /// (`RAD_CheckForPercentAny`)
    pub fn any_percent(&self, text: &str) -> Result<f32, SourceProblem> {
        Ok(self.float(self.percentage(text)?)? / 100.0)
    }

    /// The digits of a percentage.
    fn percentage<'t>(&self, text: &'t str) -> Result<&'t str, SourceProblem> {
        // just check that the string is valid
        let end = text.find(|c: char| !c.is_ascii_digit() && c != '.');
        // the number must be followed by %.  The C++ code uses only 100 characters.
        match end {
            Some(end) if end < 100 && text[end..].starts_with('%') => Ok(&text[..end]),
            _ => Err(self.problem(format!("Parameter '{text}' is not of percent type."))),
        }
    }

    /// A time in tics (`RAD_CheckForTime`).  `old` is the result if it is not a
    /// number, which is never an error.
    ///
    /// -ES- Copied from DDF_MainGetTime.
    /// FIXME: Collect all functions that are common to DDF and RTS,
    /// and move them to a new module for RTS+DDF common code.
    pub fn time(&self, text: &str, old: i32) -> Result<i32, SourceProblem> {
        // -ES- 1999/09/14 MAXT means that time should be maximal.
        if text.eq_ignore_ascii_case("maxt") {
            return Ok(i32::MAX); // -ACB- 1999/09/22 Standards, Please.
        }
        if let Some(end) = text.find('T').or(text.find('t')) {
            return self.integer(&text[..end]);
        }
        let Some(seconds) = leading_float(text) else {
            warn!("Bad time value '{text}'.");
            return Ok(old);
        };
        let tics = seconds * TICRATE;
        Ok(to_integer(if tics < 0.0 { tics - 0.5 } else { tics + 0.5 }))
    }

    /// `CheckForBoolean`
    pub fn boolean(&self, text: &str) -> Result<bool, SourceProblem> {
        match text.to_ascii_uppercase().as_str() {
            "TRUE" | "1" => Ok(true),
            "FALSE" | "0" => Ok(false),
            // Nope, it's an error.
            _ => {
                let message = format!("Bad boolean value (should be TRUE or FALSE): {text}");
                Err(self.problem(message))
            }
        }
    }

    /// The skill levels and kinds of games in which something exists
    /// (`DDF_MainGetWhenAppear`).
    pub fn when_appear(&self, text: &str) -> Result<WhenAppear, SourceProblem> {
        read_when_appear(text)
            .ok_or_else(|| self.problem(format!("Bad range in WHEN_APPEAR value: {text}")))
    }

    /// The name or the number of a thing.
    pub fn thing(&self, text: &str) -> Result<ThingReference, SourceProblem> {
        if text.starts_with(|c: char| c == '-' || c == '+' || c.is_ascii_digit()) {
            return Ok(ThingReference::Number(self.integer(text)?));
        }
        Ok(ThingReference::Name(text.to_owned()))
    }

    /// As [`Command::thing`], and `ANY` or -1 for all things.
    pub fn thing_or_any(&self, text: &str) -> Result<ThingReference, SourceProblem> {
        if same_name(text, "ANY") {
            return Ok(ThingReference::Any);
        }
        Ok(match self.thing(text)? {
            ThingReference::Number(-1) => ThingReference::Any,
            thing => thing,
        })
    }

    /// A label of a state, and optionally a number: `FOO:2` is the one after `FOO`.
    pub fn label(&self, text: &str) -> Result<LabelOffset, SourceProblem> {
        // parse the label name
        let (label, number) = text.split_once(':').unwrap_or((text, "1"));
        if label.is_empty() {
            return Err(self.problem(format!("{}: Bad label '{text}'.", self.written)));
        }
        let offset = leading_integer(number, 10).saturating_sub(1).max(0);
        Ok(LabelOffset { label: label.to_owned(), offset })
    }

    /// The tag of an optional parameter such as `TAG=5`, or 0.
    pub fn tag_option(&self, index: usize) -> Result<i32, SourceProblem> {
        let Some(text) = self.get(index) else {
            return Ok(0);
        };
        match split_keyword(text, "TAG=") {
            Some(number) => self.integer(number),
            None => {
                Err(self.problem(format!("{}: Bad keyword parameter: {text}", self.written)))
            }
        }
    }
}

/// The text after a keyword such as `TAG=`.
pub fn split_keyword<'a>(text: &'a str, keyword: &str) -> Option<&'a str> {
    let start = text.get(..keyword.len())?;
    start.eq_ignore_ascii_case(keyword).then(|| &text[keyword.len()..])
}

/// Remove the quotes from the given string.  Returns `None` if it has none
/// (`RAD_UnquoteString`).
pub fn unquote(text: &str) -> Option<String> {
    // skip initial quote
    let text = text.strip_prefix('"')?;
    let text = text.split('"').next().unwrap_or(text);
    // -AJA- 1999/09/07: check for \n. Only temporary, awaiting bison...
    Some(text.replace("\\n", "\n").replace("\\N", "\n"))
}

/// The text without its quotes, if it has some.
pub fn text_or_name(text: &str) -> String {
    unquote(text).unwrap_or_else(|| text.to_owned())
}
