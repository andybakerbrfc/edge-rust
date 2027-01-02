use edge_core::domain::{
    Action, Angle, Become, Colour, LabelOffset, ModelFrame, State, StateGraphic, StateGroup,
    StateId,
};
use edge_parse::domain::{Scanner, SourceProblem, leading_integer, same_name};

use crate::service::action_names::{ActionName, Parameter};
use crate::service::value_reader::{ValueReader, slope_of_degrees};

/// Max Number of sections a state is split info
const NUM_SPLIT: usize = 10;

/// A label with a special meaning, and the field of the model `T` in which the
/// first state after it is stored (`state_starter_t`).
pub struct StateStarter<T>(
    /// The label.
    pub &'static str,
    /// redirection label for last state
    pub &'static str,
    pub fn(&mut T) -> &mut Option<StateId>,
);

/// The states of one entry, until they are added to the list of all states.
///
/// A state can name another one before it exists.  So the names are looked up after
/// the whole entry was read.
#[derive(Default)]
pub struct StateNotes {
    new: Vec<NewState>,
    /// The position of the first and the last state in `new`.
    range: Option<(usize, usize)>,
    /// The labels in redirectors, in their first spelling.
    redirects: Vec<String>,
}

struct NewState {
    state: State,
    next: Redirect,
    jump: Redirect,
}

#[derive(Clone, Copy)]
enum Redirect {
    /// The state does not say where to go.
    Normal,
    Remove,
    /// The position of a label in `redirects`, and the number of states after it.
    Label(usize, i32),
}

impl StateNotes {
    /// Starts a new range of states, such as after a template
    /// (`DDF_StateBeginRange`).
    pub fn begin_range(&mut self) {
        self.range = None;
    }

    pub fn has_states(&self) -> bool {
        self.range.is_some()
    }

    /// Adds the new states to the list of all states.
    pub fn store(self, states: &mut Vec<State>) {
        states.extend(self.new.into_iter().map(|new| new.state));
    }

    /// Handles a field like `STATES(IDLE)` (`DDF_MainParseState`).  Returns false
    /// if the field has another name.
    pub fn set<T>(
        &mut self,
        model: &mut T,
        field: &str,
        value: &str,
        reader: &ValueReader,
        starters: &[StateStarter<T>],
        actions: &[ActionName],
    ) -> Result<bool, SourceProblem> {
        // extract label name
        let Some(label) = state_label(field) else {
            return Ok(false);
        };
        let is_weapon = actions.iter().any(|name| matches!(name.parameter, Parameter::Weapon(_)));
        // check for the "standard" states
        let starter = starters.iter().find(|starter| same_name(starter.0, label));
        let redirect = match starter {
            Some(starter) => starter.1,
            None if is_weapon => "READY",
            None => "IDLE",
        };
        let redirect = reader.is_last().then_some(redirect);
        let first = self.read_state(value, label, redirect, is_weapon, actions, reader)?;
        if let (Some(id), Some(starter)) = (first, starter) {
            *(starter.2)(model) = Some(id);
        }
        Ok(true)
    }

    /// Reads one state (`DDF_StateReadState`).  Returns its number if it is the
    /// first one after the label.
    fn read_state(
        &mut self,
        text: &str,
        label: &str,
        redirect: Option<&str>,
        is_weapon: bool,
        actions: &[ActionName],
        reader: &ValueReader,
    ) -> Result<Option<StateId>, SourceProblem> {
        // Split the state info into component parts
        // -ACB- 1998/07/26 New Procedure, for cleaner code.
        let StateText { parts, count } = StateText::split(text, reader)?;
        if count.is_some_and(|count| count < 5) {
            let message = if text.contains('[') {
                // -ES- 2000/02/02 Probably unterminated state.
                format!("DDF_MainLoadStates: Bad state '{text}', possibly missing ';'")
            } else {
                format!("Bad state '{text}'")
            };
            return Err(reader.problem(message));
        }
        let [sprite, frame, tics, brightness, action, ..] = parts;
        if sprite.is_empty() {
            return Err(reader.problem(format!("Missing sprite in state frames: `{text}'")));
        }

        //----------------REDIRECTOR HANDLING---------------
        if tics.is_empty() {
            let Some((_, last)) = self.range else {
                let message = format!("Redirector used without any states (`{text}')");
                return Err(reader.problem(message));
            };
            self.new[last].next = self.redirect(sprite, state_offset(frame));
            return Ok(None);
        }

        //---------------- ALLOCATE NEW STATE --------------
        // In Rust, the state is added after it was read completely.
        if frame.is_empty() || brightness.is_empty() {
            return Err(reader.problem(format!("Bad state frame, missing fields: {text}")));
        }
        let mut new = NewState {
            state: State {
                graphic: read_graphic(sprite, frame, reader)?,
                bright: read_brightness(brightness, reader)?,
                is_weapon,
                tics: leading_integer(tics, 10),
                label: None,
                action: None,
                next: None,
                jump: None,
            },
            next: redirect.map_or(Redirect::Normal, |label| self.redirect(label, 0)),
            jump: Redirect::Normal,
        };
        if !action.is_empty() {
            self.read_action(&mut new, action, actions, reader)?;
        }

        let is_first = reader.index() == 0;
        if is_first {
            // first state in this set of states
            // ...therefore copy the label
            new.state.label = Some(label.to_owned());
        }
        let last = self.new.len();
        self.new.push(new);
        // very first state for thing/weapon
        let first = self.range.map_or(last, |(first, _)| first);
        self.range = Some((first, last));
        Ok(is_first.then(|| StateId(reader.definitions().states.len() + last)))
    }

    /// Get Action Code Ref (Using remainder of the string).
    /// Go through all the actions, end if terminator or action found
    ///
    /// -AJA- 1999/08/10: Updated to handle a special argument.
    fn read_action(
        &mut self,
        new: &mut NewState,
        text: &str,
        actions: &[ActionName],
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        let (name, argument) = split_action(text);
        let Some(action) = actions.iter().find(|action| same_name(action.name, name)) else {
            return reader.tolerate(format!("Unknown code pointer: {text}"));
        };
        let action = match &action.parameter {
            Parameter::Nothing => None,
            Parameter::Thing(make) => {
                Some(Action::Thing(make(&mut self.argument(argument, &mut new.jump, reader))?))
            }
            Parameter::Weapon(make) => {
                Some(Action::Weapon(make(&mut self.argument(argument, &mut new.jump, reader))?))
            }
        };
        new.state.action = action;
        Ok(())
    }

    fn argument<'a>(
        &'a mut self,
        text: &'a str,
        jump: &'a mut Redirect,
        reader: &'a ValueReader<'a>,
    ) -> Argument<'a> {
        Argument { text, jump, notes: self, reader }
    }

    /// `StateGetRedirector`
    fn redirect(&mut self, label: &str, offset: i32) -> Redirect {
        if same_name(label, "REMOVE") {
            return Redirect::Remove;
        }
        self.label(label, offset)
    }

    fn label(&mut self, label: &str, offset: i32) -> Redirect {
        let found = self.redirects.iter().position(|known| same_name(known, label));
        let position = found.unwrap_or_else(|| {
            self.redirects.push(label.to_owned());
            self.redirects.len() - 1
        });
        Redirect::Label(position, offset)
    }

    /// Check through the states on an mobj and attempts to dereference any
    /// encoded state redirectors (`DDF_StateFinishRange`).
    pub fn finish(
        &mut self,
        group: &mut StateGroup,
        reader: &ValueReader,
    ) -> Result<(), SourceProblem> {
        // if no states were added, remove the unused range
        //
        // In Rust, the range is only added if there are some.
        let Some((first, last)) = self.range else {
            return Ok(());
        };
        let base = reader.definitions().states.len();
        group.ranges.push((StateId(base + first), StateId(base + last)));
        for i in first..=last {
            // handle next state ref
            let next = match self.new[i].next {
                Redirect::Normal => (i < last).then_some(StateId(base + i + 1)),
                redirect => self.resolve(redirect, group, reader)?,
            };
            // handle jump state ref
            let jump = self.resolve(self.new[i].jump, group, reader)?;
            let state = &mut self.new[i].state;
            (state.next, state.jump) = (next, jump);
        }
        Ok(())
    }

    fn resolve(
        &self,
        redirect: Redirect,
        group: &StateGroup,
        reader: &ValueReader,
    ) -> Result<Option<StateId>, SourceProblem> {
        let Redirect::Label(position, offset) = redirect else {
            return Ok(None);
        };
        let old = &reader.definitions().states;
        let has_label = |id: StateId, wanted: &str| {
            let state = old.get(id.0).unwrap_or_else(|| &self.new[id.0 - old.len()].state);
            state.label.as_ref().is_some_and(|label| same_name(label, wanted))
        };
        let label = &self.redirects[position];
        let mut found = group.find_label(label, has_label);
        // compatibility hack:
        let mut missing = label.as_str();
        if found.is_none() && same_name(label, "IDLE") {
            missing = "SPAWN";
            found = group.find_label(missing, has_label);
        }
        match found {
            Some(StateId(i)) => Ok(Some(StateId(i + offset as usize))),
            None => {
                let message = format!("Unknown label '{missing}' (object has no such frames).");
                Err(reader.problem(message))
            }
        }
    }
}

/// The parts of a state between the colons.
struct StateText<'a> {
    parts: [&'a str; NUM_SPLIT],
    /// The number of parts, or `None` for a redirector.
    count: Option<usize>,
}

impl<'a> StateText<'a> {
    /// Small procedure that takes the info and splits it into relevant stuff
    /// (`DDF_MainSplitIntoState`)
    ///
    /// -KM- 1998/12/21 Rewrote procedure, much cleaner now.
    ///
    /// -AJA- 2000/09/03: Rewrote _again_ damn it, in order to handle `:'
    ///       appearing inside brackets.
    fn split(text: &'a str, reader: &ValueReader) -> Result<StateText<'a>, SourceProblem> {
        let mut parts = [""; NUM_SPLIT];
        let mut count = 0;
        let mut brackets = 0;
        let mut first = 0;
        let characters = text.char_indices().map(|(i, c)| (i, Some(c)));
        for (i, c) in characters.chain([(text.len(), None)]) {
            match c {
                Some('(') => brackets += 1,
                Some(')') if brackets == 0 => {
                    let message = format!("Mismatched ) bracket in states: {text}");
                    return Err(reader.problem(message));
                }
                Some(')') => brackets -= 1,
                Some(':') | None if brackets == 0 => {
                    let part = &text[first..i];
                    if let Some(label) = part.strip_prefix('#') {
                        // signify that we have found redirector
                        let mut parts = [""; NUM_SPLIT];
                        parts[0] = label;
                        parts[1] = text.get(i + 1..).unwrap_or("");
                        return Ok(StateText { parts, count: None });
                    }
                    parts[count] = part;
                    count += 1;
                    first = i + 1;
                    if count == NUM_SPLIT {
                        break;
                    }
                }
                _ => {}
            }
        }
        if brackets > 0 {
            return Err(reader.problem(format!("Unclosed ( bracket in states: {text}")));
        }
        Ok(StateText { parts, count: Some(count) })
    }
}

/// The part in the brackets of `STATES(...)`, which has up to 64 characters.
fn state_label(field: &str) -> Option<&str> {
    let (start, rest) = field.split_at_checked(7)?;
    let (label, _) = rest.split_once(')')?;
    let is_valid = start.eq_ignore_ascii_case("STATES(") && !label.is_empty();
    (is_valid && label.chars().count() <= 64).then_some(label)
}

/// Small procedure that takes an action like "FOO(BAR)", and splits it
/// into two strings "FOO" and "BAR" (`DDF_MainSplitActionArg`).
///
/// -AJA- 1999/08/10: written.
fn split_action(text: &str) -> (&str, &str) {
    let parts = text.split_once('(').and_then(|(name, rest)| Some((name, rest.strip_suffix(')')?)));
    parts.filter(|_| text.chars().count() >= 4).unwrap_or((text, ""))
}

/// The number of states after a label.  The state with the label is number 1.
fn state_offset(number: &str) -> i32 {
    // C++ stores it in 16 bits.
    leading_integer(number, 10).saturating_sub(1).max(0) & 0xffff
}

fn read_graphic(
    name: &str,
    frame: &str,
    reader: &ValueReader,
) -> Result<StateGraphic, SourceProblem> {
    //----------------SPRITE NAME HANDLING--------------
    if name.chars().count() != 4 {
        return Err(reader.problem(format!(
            "DDF_MainLoadStates: Sprite names must be 4 characters long '{name}'."
        )));
    }
    let name = (!name.eq_ignore_ascii_case("NULL")).then(|| name.to_owned());

    //--------------SPRITE INDEX HANDLING---------------
    // look at the first character
    match frame.as_bytes() {
        [letter @ b'A'..=b']', ..] => {
            return Ok(StateGraphic::Sprite { name, frame: letter - b'A' });
        }
        [b'@', digit, ..] if digit.is_ascii_digit() => {
            // C++ stores it in 16 bits.
            let frame = leading_integer(&frame[1..], 10).wrapping_sub(1) as i16;
            if frame >= 0 {
                return Ok(StateGraphic::Model { name, frame: ModelFrame::Number(frame) });
            }
        }
        [b'@', letter, ..] if letter.is_ascii_alphabetic() || *letter == b'_' => {
            let frame = ModelFrame::Name(frame[1..].to_owned());
            return Ok(StateGraphic::Model { name, frame });
        }
        [b'@', ..] => {}
        _ => {
            let message = format!("DDF_MainLoadStates: Illegal sprite frame: {frame}");
            return Err(reader.problem(message));
        }
    }
    Err(reader.problem(format!("DDF_MainLoadStates: Illegal model frame: {frame}")))
}

/// STATE BRIGHTNESS LEVEL
fn read_brightness(text: &str, reader: &ValueReader) -> Result<u8, SourceProblem> {
    match text {
        "NORMAL" => Ok(0),
        "BRIGHT" => Ok(255),
        _ => match text.strip_prefix("LIT") {
            Some(level) => {
                // C++ stores it in 16 bits.
                let level = i32::from(leading_integer(level, 10) as i16);
                Ok((level * 255 / 99).clamp(0, 255) as u8)
            }
            None => {
                reader.tolerate("DDF_MainLoadStates: Lighting is not BRIGHT or NORMAL")?;
                Ok(0)
            }
        },
    }
}

/// The text in the brackets of an action.  Each action calls one of the functions,
/// which return `None` if there is no text.
pub struct Argument<'a> {
    text: &'a str,
    jump: &'a mut Redirect,
    notes: &'a mut StateNotes,
    reader: &'a ValueReader<'a>,
}

impl Argument<'_> {
    fn required<T>(&self, value: Option<T>, message: &str) -> Result<Option<T>, SourceProblem> {
        if self.text.is_empty() {
            return Ok(None);
        }
        let problem = || self.reader.problem(format!("{message}: {}", self.text));
        value.map(Some).ok_or_else(problem)
    }

    /// Parse the special argument for the state as an attack
    /// (`DDF_StateGetAttack`).
    ///
    /// -AJA- 1999/08/10: written.
    pub fn attack(&mut self) -> Result<Option<String>, SourceProblem> {
        if self.text.is_empty() {
            return Ok(None);
        }
        let attack = self.reader.find_attack(self.text);
        if attack.is_none() {
            self.reader.tolerate(format!("Unknown Attack (States): {}", self.text))?;
        }
        Ok(attack)
    }

    /// `DDF_StateGetMobj`
    pub fn thing(&mut self) -> Result<Option<String>, SourceProblem> {
        Ok((!self.text.is_empty()).then(|| self.text.to_owned()))
    }

    /// `DDF_StateGetSound`
    pub fn sound(&mut self) -> Result<Option<String>, SourceProblem> {
        self.reader.sound_name(self.text)
    }

    /// `DDF_StateGetInteger`
    pub fn integer(&mut self) -> Result<Option<i32>, SourceProblem> {
        self.required(Scanner::new(self.text).integer(), "DDF_StateGetInteger: bad value")
    }

    /// Parses two integers separated by commas (`DDF_StateGetIntPair`).
    pub fn integers(&mut self) -> Result<Option<(i32, i32)>, SourceProblem> {
        let mut scanner = Scanner::new(self.text);
        let first = scanner.integer();
        let values = first.zip(scanner.character(',').integer());
        self.required(values, "DDF_StateGetIntPair: bad values")
    }

    /// `DDF_StateGetFloat`
    pub fn float(&mut self) -> Result<Option<f32>, SourceProblem> {
        self.required(Scanner::new(self.text).float(), "DDF_StateGetFloat: bad value")
    }

    /// `DDF_StateGetPercent`
    pub fn percent(&mut self) -> Result<Option<f32>, SourceProblem> {
        // The % is not checked.  A number which is not comparable is no mistake in
        // C++.
        let value = Scanner::new(self.text).float().filter(|&value| !(value < 0.0));
        let value = value.map(|value| value / 100.0);
        self.required(value, "DDF_StateGetPercent: Bad percentage")
    }

    /// `DDF_StateGetAngle`
    pub fn angle(&mut self) -> Result<Option<Angle>, SourceProblem> {
        let value = Scanner::new(self.text).float().map(Angle::from_degrees);
        self.required(value, "DDF_StateGetAngle: bad value")
    }

    /// `DDF_StateGetSlope`
    pub fn slope(&mut self) -> Result<Option<f32>, SourceProblem> {
        let value = Scanner::new(self.text).float().map(slope_of_degrees);
        self.required(value, "DDF_StateGetSlope: bad value")
    }

    /// `DDF_StateGetRGB`
    pub fn colour(&mut self) -> Result<Option<Option<Colour>>, SourceProblem> {
        if self.text.is_empty() {
            return Ok(None);
        }
        self.reader.colour(self.text).map(Some)
    }

    /// Where to jump, and the chance (`DDF_StateGetJump`).
    pub fn jump(&mut self) -> Result<Option<f32>, SourceProblem> {
        // JUMP(label)
        // JUMP(label,chance)
        if self.text.is_empty() {
            return Ok(None);
        }
        let (label, chance) = match self.text.split_once(',') {
            // convert chance value
            Some((label, chance)) => (label, self.reader.percent(chance)?),
            None => (self.text, 1.0), // -ACB- 2001/02/04 tis a precent_t
        };
        self.check_length(label, "DDF_StateGetJump: missing label!", "label name too long!")?;
        // set the jump state
        self.set_jump(label);
        Ok(Some(chance))
    }

    /// Sets the jump_state, like DDF_StateGetJump above (`DDF_StateGetFrame`).
    pub fn frame(&mut self) -> Result<(), SourceProblem> {
        // ACTION(label)
        if !self.text.is_empty() {
            self.set_jump(self.text);
        }
        Ok(())
    }

    fn set_jump(&mut self, text: &str) {
        let LabelOffset { label, offset } = label_offset(text);
        *self.jump = self.notes.label(&label, offset);
    }

    /// `DDF_StateGetBecome`
    pub fn become_thing(&mut self) -> Result<Option<Become>, SourceProblem> {
        // BECOME(typename)
        // BECOME(typename,label)
        if self.text.is_empty() {
            return Ok(None);
        }
        // get type name
        let (thing, start) = match self.text.split_once(',') {
            Some((thing, start)) => (thing, Some(start)),
            None => (self.text, None),
        };
        let missing = "DDF_StateGetBecome: missing type name!";
        self.check_length(thing, missing, "type name too long!")?;
        let thing = thing.split(':').next().unwrap_or(thing).to_owned();
        // get start label (if present)
        let Some(start) = start else {
            let start = LabelOffset { label: "IDLE".to_owned(), offset: 0 };
            return Ok(Some(Become { thing, start }));
        };
        self.check_length(start, "DDF_StateGetBecome: missing label!", "label too long!")?;
        // Another comma ends the label.
        let end = start.find([':', ',']).unwrap_or(start.len());
        let start = if start[end..].starts_with(',') { &start[..end] } else { start };
        Ok(Some(Become { thing, start: label_offset(start) }))
    }

    fn check_length(
        &self,
        name: &str,
        missing: &str,
        too_long: &str,
    ) -> Result<(), SourceProblem> {
        match name.chars().count() {
            0 => Err(self.reader.problem(missing)),
            1..=75 => Ok(()),
            _ => {
                let (function, _) = missing.split_once(' ').unwrap_or((missing, ""));
                Err(self.reader.problem(format!("{function} {too_long}")))
            }
        }
    }
}

/// `LABEL` or `LABEL:NUMBER`
pub fn label_offset(text: &str) -> LabelOffset {
    let (label, offset) = text.split_once(':').unwrap_or((text, ""));
    LabelOffset { label: label.to_owned(), offset: state_offset(offset) }
}
