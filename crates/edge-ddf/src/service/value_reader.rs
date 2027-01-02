use edge_core::domain::{Angle, ClassSet, Colour, Definitions, WhenAppear};
use edge_parse::domain::{
    FlagChange, FlagName, Scanner, SourceProblem, Strictness, find_choice, find_flag, leading_float,
    leading_integer, read_colour, read_sound_name, read_when_appear, same_name, to_integer,
};

use crate::domain::{DefEntry, DefFile, RepeatedWarning};

const TICRATE: f32 = 35.0;

/// Turns the texts of one entry into numbers and names, and reports mistakes.
pub struct ValueReader<'a> {
    file: &'a DefFile,
    entry: &'a DefEntry,
    strictness: Strictness,
    definitions: &'a Definitions,
    /// The position of the model in the list of its kind.
    position: usize,
    /// The line of the value which is being read.
    line: u32,
    /// Its position in the list of values.
    index: usize,
    is_last: bool,
}

impl<'a> ValueReader<'a> {
    pub fn new(
        file: &'a DefFile,
        entry: &'a DefEntry,
        strictness: Strictness,
        definitions: &'a Definitions,
    ) -> ValueReader<'a> {
        ValueReader {
            file,
            entry,
            strictness,
            definitions,
            position: 0,
            line: entry.line,
            index: 0,
            is_last: false,
        }
    }

    pub fn set_position(&mut self, position: usize) {
        self.position = position;
    }

    /// Continues with this value.  Mistakes from here on are in its line.
    pub fn go_to(&mut self, line: u32, index: usize, is_last: bool) {
        self.line = line;
        self.index = index;
        self.is_last = is_last;
    }

    /// All definitions which were loaded so far.  The one which is being changed is
    /// in its list, but still has its old values.
    pub fn definitions(&self) -> &'a Definitions {
        self.definitions
    }

    /// The position of the current value in its list.
    pub fn index(&self) -> usize {
        self.index
    }

    /// The current value is the last one in its list.
    pub fn is_last(&self) -> bool {
        self.is_last
    }

    /// The entry with the name of another one, whose values are copied.  `found` is
    /// the position of the other one.  A definition cannot be its own template.
    pub fn template<T>(
        &self,
        models: &'a [T],
        found: Option<usize>,
        message: impl Into<String>,
    ) -> Result<&'a T, SourceProblem> {
        match found.filter(|&i| i != self.position) {
            Some(i) => Ok(&models[i]),
            None => Err(self.problem(message)),
        }
    }

    /// The name of an entry, or another one if it is empty.
    pub fn name_or(
        &self,
        name: &str,
        message: &str,
        replacement: &str,
    ) -> Result<String, SourceProblem> {
        if name.is_empty() {
            self.tolerate(message)?;
            return Ok(replacement.to_owned());
        }
        Ok(name.to_owned())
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

    /// Warns about something which is no mistake.
    pub fn warn(&self, message: impl Into<String>) {
        self.strictness.warn(self.problem(message));
    }

    pub fn warn_repeated(&self, warning: &RepeatedWarning, message: impl Into<String>) {
        self.strictness.warn_as(warning.target, self.problem(message));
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

    /// As [`ValueReader::integer`], and stores the number.
    pub fn read_integer(&self, text: &str, target: &mut i32) -> Result<(), SourceProblem> {
        *target = self.integer(text)?.unwrap_or(*target);
        Ok(())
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

    /// As [`ValueReader::time`], and stores the number.
    pub fn read_time(&self, text: &str, target: &mut i32) -> Result<(), SourceProblem> {
        *target = self.time(text)?.unwrap_or(*target);
        Ok(())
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

    /// A number, or a percentage of any size (`DDF_MainGetFloat`).
    pub fn float(&self, text: &str) -> Result<f32, SourceProblem> {
        if text.contains('%') { self.any_percent(text) } else { self.plain_float(text) }
    }

    /// Like [`ValueReader::percent`], but allows percentages outside of the
    /// 0-100% range (which is useful in same instances)
    /// (`DDF_MainGetPercentAny`).
    pub fn any_percent(&self, text: &str) -> Result<f32, SourceProblem> {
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

    /// An angle in degrees (`DDF_MainGetAngle`).
    ///
    /// -AJA- 1999/09/11: Added DDF_MainGetAngle and DDF_MainGetSlope.
    pub fn angle(&self, text: &str) -> Result<Angle, SourceProblem> {
        let Some(degrees) = leading_float(text) else {
            return Err(self.problem(format!("Bad angle value: {text}")));
        };
        if to_integer(degrees) == 360 {
            return Ok(Angle::from_degrees(359.5));
        }
        if degrees > 360.0 {
            self.tolerate(format!("Angle '{text}' too large (must be less than 360)"))?;
        }
        Ok(Angle::from_degrees(degrees))
    }

    /// The slope of an angle in degrees (`DDF_MainGetSlope`).
    pub fn slope(&self, text: &str) -> Result<f32, SourceProblem> {
        match leading_float(text) {
            Some(degrees) => Ok(slope_of_degrees(degrees)),
            None => Err(self.problem(format!("Bad slope value: {text}"))),
        }
    }

    /// A colour, or `None` for `NONE` (`DDF_MainGetRGB`).
    pub fn colour(&self, text: &str) -> Result<Option<Colour>, SourceProblem> {
        read_colour(text).map_err(|()| self.problem(format!("Bad RGB colour value: {text}")))
    }

    /// The skill levels and kinds of games in which something exists
    /// (`DDF_MainGetWhenAppear`).
    pub fn when_appear(&self, text: &str) -> Result<WhenAppear, SourceProblem> {
        read_when_appear(text)
            .ok_or_else(|| self.problem(format!("Bad range in WHEN_APPEAR value: {text}")))
    }

    /// The name of a colourmap (`DDF_MainGetColourmap`).
    pub fn colourmap_name(&self, text: &str) -> Result<String, SourceProblem> {
        let found = self.definitions.colourmaps.iter().any(|map| same_name(&map.name, text));
        if text.is_empty() || !found {
            return Err(self.problem(format!("DDF_MainGetColourmap: No such colourmap '{text}'")));
        }
        Ok(text.to_owned())
    }

    /// The name of a font (`DDF_MainLookupFont`).
    pub fn font_name(&self, text: &str) -> Result<String, SourceProblem> {
        let found = self.definitions.fonts.iter().any(|font| same_name(&font.name, text));
        if text.is_empty() || !found {
            return Err(self.problem(format!("Unknown font: {text}")));
        }
        Ok(text.to_owned())
    }

    /// The name of a sound (`DDF_MainLookupSound`).  `None` if there is no such
    /// sound.
    pub fn sound_name(&self, text: &str) -> Result<Option<String>, SourceProblem> {
        read_sound_name(text, &self.definitions.sounds, &|message| self.tolerate(message))
    }

    /// The name of an attack (`DDF_MainRefAttack`).  `None` if there is no such
    /// attack.
    pub fn attack_name(&self, text: &str) -> Result<Option<String>, SourceProblem> {
        let attack = self.find_attack(text);
        if attack.is_none() {
            self.tolerate(format!("Unknown Attack: {text}"))?;
        }
        Ok(attack)
    }

    pub fn find_attack(&self, text: &str) -> Option<String> {
        let found = self.definitions.attacks.iter().any(|attack| same_name(&attack.name, text));
        (found && !text.is_empty()).then(|| text.to_owned())
    }

    /// Sets or clears a flag whose name can have a prefix.  `message` introduces an
    /// unknown name.
    pub fn flag<T: Copy>(
        &self,
        text: &str,
        flags: &[FlagName<T>],
        message: &str,
        set: impl FnOnce(T, bool),
    ) -> Result<(), SourceProblem> {
        match find_flag(text, flags) {
            Some(FlagChange::Set(flag)) => set(flag, true),
            Some(FlagChange::Clear(flag)) => set(flag, false),
            _ => self.tolerate(format!("{message}: {text}"))?,
        }
        Ok(())
    }

    /// One of several names.  An unknown one is ignored.
    pub fn choice<T: Copy>(
        &self,
        text: &str,
        choices: &[(&str, T)],
        message: &str,
        target: &mut T,
    ) -> Result<(), SourceProblem> {
        match find_choice(text, choices) {
            Some(choice) => *target = choice,
            None => self.tolerate(format!("{message}: {text}"))?,
        }
        Ok(())
    }
}

/// Letters from A to Z, ranges such as `A-C`, or a number (`DDF_MainGetBitSet`).
pub fn class_set(text: &str) -> ClassSet {
    // allow a numeric value
    if let Some(number) = Scanner::new(text).integer() {
        return ClassSet(number);
    }
    let text = text.as_bytes();
    let mut classes = ClassSet::EMPTY;
    for (i, &first) in text.iter().enumerate() {
        if !first.is_ascii_uppercase() {
            continue;
        }
        // handle ranges
        let last = match text[i + 1..] {
            [b'-', last, ..] if last.is_ascii_uppercase() && last >= first => last,
            _ => first,
        };
        classes.insert_range(first, last);
    }
    classes
}

/// Decode a keyword followed by something in () brackets.  `size` gives
/// the maximum size of the output buffers.  The outer keyword is required
/// to be non-empty, though the inside can be empty.  Returns `None` if
/// cannot be parsed (e.g. no brackets).  Handles strings.
/// (`DDF_MainDecodeBrackets`)
pub fn decode_brackets(text: &str, size: usize) -> Option<(&str, &str)> {
    let (outer, rest) = text.split_once('(')?;
    let mut in_string = false;
    let mut characters = rest.char_indices();
    let end = loop {
        match characters.next()? {
            // handle escaped quotes
            (i, '\\') if rest[i..].starts_with("\\\"") => {
                characters.next();
            }
            (_, '"') => in_string = !in_string,
            (i, ')') if !in_string => break i,
            _ => {}
        }
    };
    let inner = &rest[..end];
    let fits = outer.chars().count() < size && inner.chars().count() < size;
    (!outer.is_empty() && fits).then_some((outer, inner))
}

/// The slope of an angle in degrees, which cannot be steeper than 89.5.
pub fn slope_of_degrees(degrees: f32) -> f32 {
    Angle::from_degrees(degrees.clamp(-89.5, 89.5)).tangent()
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
