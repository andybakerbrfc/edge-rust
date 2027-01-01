use edge_core::domain::Sound;
use edge_parse::domain::{SourceProblem, Strictness, leading_float, leading_integer, same_name};

use crate::domain::{DefEntry, DefFile};

const TICRATE: f32 = 35.0;

/// Turns the texts of one entry into numbers and names, and reports mistakes.
pub struct ValueReader<'a> {
    file: &'a DefFile,
    entry: &'a DefEntry,
    strictness: Strictness,
    sounds: &'a [Sound],
    /// The line of the value which is being read.
    line: u32,
}

impl<'a> ValueReader<'a> {
    pub fn new(
        file: &'a DefFile,
        entry: &'a DefEntry,
        strictness: Strictness,
        sounds: &'a [Sound],
    ) -> ValueReader<'a> {
        ValueReader { file, entry, strictness, sounds, line: entry.line }
    }

    /// Mistakes from here on are in this line.
    pub fn go_to(&mut self, line: u32) {
        self.line = line;
    }

    pub fn problem(&self, message: impl Into<String>) -> SourceProblem {
        let plus = if self.entry.extends { "++" } else { "" };
        SourceProblem {
            message: message.into(),
            source: self.file.source.name.clone(),
            line: self.line,
            entry: Some(format!("[{plus}{}]", self.entry.name)),
            line_text: self.file.source.line(self.line),
        }
    }

    /// Reports a mistake which can be ignored.
    pub fn tolerate(&self, message: impl Into<String>) -> Result<(), SourceProblem> {
        self.strictness.tolerate(self.problem(message))
    }

    /// Get numeric value directly from the file (`DDF_MainGetNumeric`).
    /// `None` if it is not a number: the old value stays.
    pub fn integer(&self, text: &str) -> Result<Option<i32>, SourceProblem> {
        if text.starts_with(|c: char| c.is_ascii_alphabetic()) {
            self.tolerate(format!("Bad numeric value: {text}"))?;
            return Ok(None);
        }
        // -KM- 1999/01/29 strtol accepts hex and decimal.
        Ok(Some(leading_integer(text, 0)))
    }

    /// A time in tics (`DDF_MainGetTime`).  `None` if it is not a number: the
    /// old value stays.
    ///
    /// -KM- 1998/09/27 You can end a number with T to specify tics; ie 35T
    /// means 35 tics while 3.5 means 3.5 seconds.
    pub fn time(&self, text: &str) -> Result<Option<i32>, SourceProblem> {
        // -ES- 1999/09/14 MAXT means that time should be maximal.
        if text.eq_ignore_ascii_case("maxt") {
            return Ok(Some(i32::MAX)); // -ACB- 1999/09/22 Standards, Please.
        }
        if text.contains('T') {
            return self.integer(text);
        }
        match leading_float(text) {
            Some(seconds) => Ok(Some(to_integer(seconds * TICRATE))),
            None => Err(self.problem(format!("Bad time value: {text}"))),
        }
    }

    /// Gets the string and checks the length is valid for a lump
    /// (`DDF_MainGetLumpName`).
    pub fn lump_name(&self, text: &str) -> Result<String, SourceProblem> {
        match text.chars().count() {
            0..=8 => {}
            9 => self.tolerate(format!("Name {text} too long (should be 8 characters or less)"))?,
            _ => {
                let message = format!("Name {text} too long (must be 8 characters or less)");
                return Err(self.problem(message));
            }
        }
        Ok(text.to_owned())
    }

    /// Get true/false from the file (`DDF_MainGetBoolean`).
    ///
    /// -KM- 1998/09/01 Gets a true/false value
    pub fn boolean(&self, text: &str) -> Result<bool, SourceProblem> {
        match text.to_ascii_uppercase().as_str() {
            "TRUE" | "1" => Ok(true),
            "FALSE" | "0" => Ok(false),
            _ => Err(self.problem(format!("Bad boolean value: {text}"))),
        }
    }

    /// A number, or a percentage of any size (`DDF_MainGetFloat` and
    /// `DDF_MainGetPercentAny`).
    pub fn float(&self, text: &str) -> Result<f32, SourceProblem> {
        if !text.contains('%') {
            return self.plain_float(text);
        }
        match percentage(text) {
            (number, true) => Ok(self.plain_float(number)? / 100.0),
            (number, false) => {
                self.tolerate_bad_percentage(text)?;
                // -AJA- 2001/01/27: backwards compatibility
                self.plain_float(number)
            }
        }
    }

    /// Reads percentages (0%..100%).  The result is from 0 to 1
    /// (`DDF_MainGetPercent`).
    pub fn percent(&self, text: &str) -> Result<f32, SourceProblem> {
        let (number, is_percentage) = percentage(text);
        // the number must be followed by %
        if !is_percentage {
            self.tolerate_bad_percentage(text)?;
            // -AJA- 2001/01/27: backwards compatibility
            return Ok(self.plain_float(number)?.clamp(0.0, 1.0));
        }
        let value = self.plain_float(number)?;
        if value > 100.0 {
            let message = format!("Bad percent value '{number}': Must be between 0% and 100%");
            return Err(self.problem(message));
        }
        Ok(value / 100.0)
    }

    fn tolerate_bad_percentage(&self, text: &str) -> Result<(), SourceProblem> {
        self.tolerate(format!("Bad percent value '{text}': Should be a number followed by %"))
    }

    /// `DoGetFloat`
    fn plain_float(&self, text: &str) -> Result<f32, SourceProblem> {
        let message = || self.problem(format!("Bad floating point value: {text}"));
        leading_float(text).ok_or_else(message)
    }

    /// The name of a sound (`DDF_MainLookupSound`).  `None` if there is no such
    /// sound.
    ///
    /// -ACB- 1998/07/08 Checked the S_sfx table for sfx names.
    /// -ACB- 1998/07/18 Removed to the need set *currentcmdlist[commandref].data to -1
    /// -KM- 1998/09/27 Fixed this func because of sounds.ddf
    /// -KM- 1998/10/29 sfx_t finished
    pub fn sound_name(&self, text: &str) -> Result<Option<String>, SourceProblem> {
        // NULL Sound
        if text.is_empty() || same_name(text, "NULL") {
            return Ok(None);
        }
        if Sound::find_all(self.sounds, text).is_empty() {
            let start: String = text.chars().take(8).collect();
            self.tolerate(format!("Unknown SFX: '{start}'"))?;
            return Ok(None);
        }
        Ok(Some(text.to_owned()))
    }
}

/// The digits at the start of a percentage, and true if a `%` follows.  Without
/// it, the whole text is returned.  The C++ code uses only 100 characters.
fn percentage(text: &str) -> (&str, bool) {
    let text = text.char_indices().nth(100).map_or(text, |(end, _)| &text[..end]);
    let end = text.find(|c: char| !c.is_ascii_digit() && c != '.');
    match end {
        Some(end) if text[end..].starts_with('%') => (&text[..end], true),
        _ => (text, false),
    }
}

/// `(int)value` in C++ on x86: numbers which do not fit become the smallest
/// integer.  In Rust, `as` returns the nearest one.
fn to_integer(value: f32) -> i32 {
    // -2^31 to 2^31, which `f32` can store exactly
    let fits = (-2147483648.0..2147483648.0).contains(&value);
    if fits { value as i32 } else { i32::MIN }
}
