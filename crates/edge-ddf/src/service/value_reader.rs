use edge_parse::domain::{SourceProblem, Strictness, leading_float, leading_integer, same_name};

use crate::domain::{DefEntry, DefFile};

const TICRATE: f32 = 35.0;

/// Turns the texts of one entry into numbers and names, and reports mistakes.
pub struct ValueReader<'a> {
    file: &'a DefFile,
    entry: &'a DefEntry,
    strictness: Strictness,
    /// The line of the value which is being read.
    line: u32,
}

impl<'a> ValueReader<'a> {
    pub fn new(file: &'a DefFile, entry: &'a DefEntry, strictness: Strictness) -> ValueReader<'a> {
        ValueReader { file, entry, strictness, line: entry.line }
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

    /// The name of a sound (`DDF_MainLookupSound`).
    ///
    /// The C++ code looks for the sound here, and gives a warning if there is
    /// none.  That needs the definitions of sounds, which are not ported yet.
    ///
    /// -ACB- 1998/07/08 Checked the S_sfx table for sfx names.
    /// -ACB- 1998/07/18 Removed to the need set *currentcmdlist[commandref].data to -1
    /// -KM- 1998/09/27 Fixed this func because of sounds.ddf
    /// -KM- 1998/10/29 sfx_t finished
    pub fn sound_name(&self, text: &str) -> Option<String> {
        // NULL Sound
        let silent = text.is_empty() || same_name(text, "NULL");
        (!silent).then(|| text.to_owned())
    }
}

/// `(int)value` in C++ on x86: numbers which do not fit become the smallest
/// integer.  In Rust, `as` returns the nearest one.
fn to_integer(value: f32) -> i32 {
    // -2^31 to 2^31, which `f32` can store exactly
    let fits = (-2147483648.0..2147483648.0).contains(&value);
    if fits { value as i32 } else { i32::MIN }
}
