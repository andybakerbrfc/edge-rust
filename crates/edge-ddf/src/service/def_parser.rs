//! The parser for DDF files.
//!
//! It gets tokens from [`DefLexer`] and follows the grammar in
//! `docs/edge-ddf-bnf.md`.  There is one method for each part of the grammar.
//!
//! The C++ version reads single characters instead, and calls functions which
//! change the definitions while it reads.  It was written for computers with
//! little memory.  This is its original description:
//!
//! Description of the DDF Parser:
//!
//! The DDF Parser is a simple reader that is very limited in error checking,
//! however it can adapt to most tasks, as is required for the variety of stuff
//! need to be loaded in order to configure the EDGE Engine.
//!
//! The parser will read an ascii file, character by character an interpret each
//! depending in which mode it is in; Unless an error is encountered or a called
//! procedure stops the parser, it will read everything until EOF is encountered.
//!
//! When the parser function is called, a pointer to a readinfo_t is passed and
//! contains all the info needed, it contains:
//!
//! * filename              - filename to be read, returns error if NULL
//! * DDF_MainCheckName     - function called when a def has been just been started
//! * DDF_MainCheckCmd      - function called when we need to check a command
//! * DDF_MainCreateEntry   - function called when a def has been completed
//! * DDF_MainFinishingCode - function called when EOF is read
//! * currentcmdlist        - Current list of commands
//!
//! Also when commands are referenced, they use currentcmdlist, which is a pointer
//! to a list of entries, the entries are formatted like this:
//!
//! * name - name of command
//! * routine - function called to interpret info
//! * numeric - void pointer to an value (possibly used by routine)
//!
//! name is compared with the read command, to see if it matchs.
//! routine called to interpret info, if command name matches read command.
//! numeric is used if a numeric value needs to be changed, by routine.
//!
//! The different parser modes are:
//!  waiting_newdef
//!  reading_newdef
//!  reading_command
//!  reading_data
//!  reading_remark
//!  reading_string
//!
//! 'waiting_newdef' is only set at the start of the code, At this point every
//! character with the exception of DEFSTART is ignored. When DEFSTART is
//! encounted, the parser will switch to reading_newdef. DEFSTART the parser
//! will only switches modes and sets firstgo to false.
//!
//! 'reading_newdef' reads all alphanumeric characters and the '_' character - which
//! substitudes for a space character (whitespace is ignored) - until DEFSTOP is read.
//! DEFSTOP passes the read string to DDF_MainCheckName and then clears the string.
//! Mode reading_command is now set. All read stuff is passed to char *buffer.
//!
//! 'reading_command' picks out all the alphabetic characters and passes them to
//! buffer as soon as COMMANDREAD is encountered; DDF_MainReadCmd looks through
//! for a matching command, if none is found a fatal error is returned. If a matching
//! command is found, this function returns a command reference number to command ref
//! and sets the mode to reading_data. if DEFSTART is encountered the procedure will
//! clear the buffer, run DDF_MainCreateEntry (called this as it reflects that in Items
//! & Scenery if starts a new mobj type, in truth it can do anything procedure wise) and
//! then switch mode to reading_newdef.
//!
//! 'reading_data' passes alphanumeric characters, plus a few other characters that
//! are also needed. It continues to feed buffer until a SEPARATOR or a TERMINATOR is
//! found. The difference between SEPARATOR and TERMINATOR is that a TERMINATOR refs
//! the cmdlist to find the routine to use and then sets the mode to reading_command,
//! whereas SEPARATOR refs the cmdlist to find the routine and a looks for more data
//! on the same command. This is how the multiple states and specials are defined.
//!
//! 'reading_remark' does not process any chars except REMARKSTOP, everything else is
//! ignored. This mode is only set when REMARKSTART is found, when this happens the
//! current mode is held in formerstatus, which is restored when REMARKSTOP is found.
//!
//! 'reading_string' is set when the parser is going through data (reading_data) and
//! encounters STRINGSTART and only stops on a STRINGSTOP. When reading_string,
//! everything that is an ASCII char is read (which the exception of STRINGSTOP) and
//! passed to the buffer. REMARKS are ignored in when reading_string and the case is
//! take notice of here.
//!
//! The maximum size of BUFFER is set in the BUFFERSIZE define.
//!
//! DDF_MainReadFile & DDF_MainProcessChar handle the main processing of the file, all
//! the procedures in the other DDF files (which the exceptions of the Inits) are
//! called directly or indirectly. DDF_MainReadFile handles to opening, closing and
//! calling of procedures, DDF_MainProcessChar makes sense from the character read
//! from the file.

use edge_parse::domain::{ParserOptions, SourceProblem, SourceText, is_space, until_zero};

use crate::domain::{DefEntry, DefField, DefFile, DefKind, DefValue};
use crate::service::def_lexer::{DefLexer, Lexeme, Token};

pub struct DefParser<'a> {
    source: &'a SourceText,
    options: ParserOptions,
    lexer: DefLexer<'a>,
    // -AJA- 1999/09/12: Made these static.  The variable `defines' was
    //       clashing with the one in rad_trig.c.  Ugh.
    //
    // In Rust, each parser has its own.
    /// Names and values.
    defines: Vec<(&'a [u8], Vec<u8>)>,
    /// The name or value which is being read.  It can consist of several
    /// tokens, because white space does not matter.
    text: Vec<u8>,
    /// The first entry has started.
    in_entry: bool,
    /// For messages, with its brackets.
    entry_name: Option<String>,
    file: DefFile,
}

impl<'a> DefParser<'a> {
    pub fn new(kind: DefKind, source: &'a SourceText, options: ParserOptions) -> DefParser<'a> {
        DefParser {
            source,
            options,
            lexer: DefLexer::new(source),
            defines: Vec::new(),
            text: Vec::new(),
            in_entry: false,
            entry_name: None,
            file: DefFile {
                kind,
                source: source.clone(),
                clear_all: false,
                entries: Vec::new(),
            },
        }
    }

    /// `<file>`
    ///
    /// -ACB- 1998/08/10 Added the string reading code
    /// -ACB- 1998/09/28 DDF_ReadFunction Localised here
    /// -ES- 2000/02/29 Added
    ///
    /// -ACB- 1998/09/12 Copy file to memory: Read until end. Speed optimisation.
    ///
    /// The file is in memory before it comes here.
    pub fn run(mut self) -> Result<DefFile, SourceProblem> {
        if !self.parse_marker()? {
            return Ok(self.file);
        }
        // Anything before the first entry is ignored.
        loop {
            match self.next()?.token {
                Token::End => return Ok(self.file),
                Token::Symbol(b'[') => break,
                _ => {}
            }
        }
        self.in_entry = true;
        loop {
            self.parse_entry_name()?;
            if !self.parse_fields()? {
                return Ok(self.file);
            }
        }
    }

    /// `<marker>`.  Returns false if the file is empty.
    ///
    /// -ES- 2000/02/29 Added tag check.
    fn parse_marker(&mut self) -> Result<bool, SourceProblem> {
        let start = self.next()?;
        match start.token {
            Token::End => return Ok(false),
            Token::Symbol(b'<') => {}
            _ => return Err(self.problem(start.line, "DDF: File must start with a tag!")),
        }
        loop {
            let Lexeme { token, line } = self.next()?;
            match token {
                Token::Symbol(b'>') => {
                    let marker = SourceText::decode(until_zero(&self.text));
                    let expected = self.file.kind.marker();
                    if marker.eq_ignore_ascii_case(expected) {
                        return Ok(true);
                    }
                    let message = format!("Start tag <{expected}> expected, found <{marker}>!");
                    return Err(self.problem(line, message));
                }
                Token::Word(word) => self.text.extend(word),
                Token::Symbol(symbol) => self.text.push(symbol),
                _ => return Err(self.problem(line, "Unclosed <> brackets detected.")),
            }
        }
    }

    /// `<entry-name>`, after its `[`
    fn parse_entry_name(&mut self) -> Result<(), SourceProblem> {
        self.text.clear();
        self.entry_name = None;
        loop {
            let Lexeme { token, line } = self.next()?;
            match token {
                Token::Symbol(b']') => {
                    let name = SourceText::decode(&self.text);
                    self.text.clear();
                    self.entry_name = Some(format!("[{name}]"));

                    // -AJA- 2009/07/27: extend an existing entry
                    let (name, extends) = match name.strip_prefix("++") {
                        Some(name) => (name.to_owned(), true),
                        None => (name, false),
                    };
                    self.file.entries.push(DefEntry { name, extends, line, fields: Vec::new() });
                    return Ok(());
                }
                // Other characters are ignored.
                Token::Word(word) => self.add_word(word, b"_:+"),
                Token::Symbol(_) => {}
                _ => return Err(self.problem(line, "Unclosed [] brackets detected.")),
            }
        }
    }

    /// `<field>*`.  Returns true if another entry follows, whose `[` has been
    /// read.
    fn parse_fields(&mut self) -> Result<bool, SourceProblem> {
        loop {
            let Lexeme { token, line } = self.next()?;
            match token {
                Token::Symbol(b'=') => {
                    let name = SourceText::decode(&self.text);
                    self.text.clear();
                    let field = self.parse_values(name)?;
                    // An unfinished field may have no values at all.
                    if !field.values.is_empty() {
                        let entry = self.file.entries.last_mut();
                        entry.expect("its name was read").fields.push(field);
                    }
                }
                // The text is not cleared, so it becomes part of the next
                // field name.
                Token::Symbol(b';') => {
                    self.tolerate(line, "Badly formed command: Unexpected semicolon `;'")?;
                }
                Token::Symbol(b'[') => return Ok(true),
                // Other characters are ignored.
                Token::Word(word) => self.add_word(word, b"_."),
                Token::Symbol(symbol @ (b'(' | b')')) => self.text.push(symbol),
                Token::Symbol(_) => {}
                _ => return Ok(false),
            }
        }
    }

    /// `<values>` and the `;` after them
    fn parse_values(&mut self, name: String) -> Result<DefField, SourceProblem> {
        let mut field = DefField { name, values: Vec::new(), finished: false };
        let mut bracket_level = 0;
        loop {
            let Lexeme { token, line } = self.next()?;
            match token {
                Token::Word(word) => self.add_value_word(word, line)?,

                // -ACB- 1998/08/10 Check for string start
                Token::Symbol(b'"') => self.parse_quoted_text()?,

                Token::Symbol(b';') => {
                    if field.name.is_empty() {
                        return Err(self.problem(line, "Unexpected semicolon `;'."));
                    }
                    if bracket_level > 0 {
                        return Err(self.problem(line, "Missing ')' bracket in ddf command."));
                    }
                    field.values.push(self.take_value(line));
                    field.finished = true;
                    return Ok(field);
                }

                Token::Symbol(b',') if bracket_level == 0 => {
                    if field.name.is_empty() {
                        return Err(self.problem(line, "Unexpected comma `,'."));
                    }
                    field.values.push(self.take_value(line));
                }

                // -AJA- 2000/10/02: support for () brackets
                Token::Symbol(b'(') => {
                    bracket_level += 1;
                    self.text.push(b'(');
                }
                Token::Symbol(b')') => {
                    if bracket_level == 0 {
                        return Err(self.problem(line, "Unexpected `)' bracket."));
                    }
                    bracket_level -= 1;
                    self.text.push(b')');
                }
                Token::Symbol(symbol @ (b',' | b'[' | b']')) => self.text.push(symbol),
                Token::Symbol(symbol) => self.illegal_character(symbol, line)?,

                _ => {
                    if bracket_level > 0 {
                        return Err(self.problem(line, "Unclosed () brackets detected."));
                    }
                    self.tolerate(line, "Unfinished DDF command on last line.")?;
                    return Ok(field);
                }
            }
        }
    }

    /// `<text>`, after its first `"`
    ///
    /// -ACB- 1998/08/10 String Handling
    fn parse_quoted_text(&mut self) -> Result<(), SourceProblem> {
        loop {
            let lexeme = self.lexer.next_in_text();
            let Some(Lexeme { token, line }) = self.run_directive(lexeme)? else {
                continue;
            };
            match token {
                Token::Text(text) => self.text.extend(text),
                Token::LineEndInText => self.tolerate(line, "Unclosed string detected.")?,
                // the `"`, or the end of the file, which `parse_values` handles
                _ => return Ok(()),
            }
        }
    }

    /// Adds the letters, digits and `others` of a word to the text, in upper
    /// case.
    fn add_word(&mut self, word: &[u8], others: &[u8]) {
        let allowed = word.iter().filter(|c| c.is_ascii_alphanumeric() || others.contains(c));
        self.text.extend(allowed.map(u8::to_ascii_uppercase));
    }

    fn add_value_word(&mut self, word: &[u8], line: u32) -> Result<(), SourceProblem> {
        for &character in word {
            // Sprite Data - more than a few exceptions....
            if character.is_ascii_alphanumeric() || b"_-:.\\!#%+@?".contains(&character) {
                self.text.push(character.to_ascii_uppercase());
            } else if character.is_ascii_graphic() {
                self.illegal_character(character, line)?;
            }
        }
        Ok(())
    }

    fn illegal_character(&self, character: u8, line: u32) -> Result<(), SourceProblem> {
        let character = char::from(character);
        self.tolerate(line, format!("DDF: Illegal character '{character}' found."))
    }

    /// Ends a value, and replaces it if there is a `#DEFINE` for it
    /// (`DDF_MainGetDefine`).
    fn take_value(&mut self, line: u32) -> DefValue {
        let name = until_zero(&self.text);
        let define = self.defines.iter().find(|(n, _)| n.eq_ignore_ascii_case(name));
        let text = SourceText::decode(define.map_or(name, |(_, value)| value));
        self.text.clear();
        DefValue { text, line }
    }

    /// The next token which is part of the grammar: a word, a symbol or the
    /// end.
    fn next(&mut self) -> Result<Lexeme<'a>, SourceProblem> {
        loop {
            let lexeme = self.lexer.next_token();
            let Some(lexeme) = self.run_directive(lexeme)? else {
                continue;
            };
            match lexeme.token {
                // -AJA- 1999/09/26: Handle unmatched '}' better.
                Token::Symbol(b'}') => {
                    let message = "DDF: Encountered '}' without previous '{'.";
                    return Err(self.problem(lexeme.line, message));
                }
                // -AJA- 1999/10/21: check for unclosed comments
                Token::EndInComment => {
                    return Err(self.problem(lexeme.line, "Unclosed comments detected."));
                }
                _ => return Ok(lexeme),
            }
        }
    }

    /// Directives can be anywhere, even in comments and texts, so they are not
    /// part of the grammar.  Other tokens are returned.
    fn run_directive(&mut self, lexeme: Lexeme<'a>) -> Result<Option<Lexeme<'a>>, SourceProblem> {
        let line = lexeme.line;
        match lexeme.token {
            Token::Define { name, value } => {
                if self.defines.iter().any(|(n, _)| n.eq_ignore_ascii_case(name)) {
                    let name = SourceText::decode(name);
                    return Err(self.problem(line, format!("Redefinition of '{name}'")));
                }
                self.defines.push((name, value));
                self.text.clear();
            }
            Token::UnfinishedDefine { name } => {
                let name = SourceText::decode(name);
                return Err(self.problem(line, format!("#DEFINE '{name}' as what?!")));
            }
            Token::ClearAll => {
                if self.in_entry {
                    let message = "#CLEARALL cannot be used inside an entry !";
                    return Err(self.problem(line, message));
                }
                self.file.clear_all = true;
            }
            Token::Version(text) => {
                if self.in_entry {
                    let message = "#VERSION cannot be used inside an entry !";
                    return Err(self.problem(line, message));
                }
                self.check_version(text, line)?;
            }
            _ => return Ok(Some(lexeme)),
        }
        Ok(None)
    }

    /// `DDF_ParseVersion`
    fn check_version(&self, text: &[u8], line: u32) -> Result<(), SourceProblem> {
        let spaces = text.iter().take_while(|&&c| is_space(c)).count();
        let number = &text[spaces..];
        let digits = match number {
            [a, b'.', b, c, ..] if spaces > 0 => [*a, *b, *c],
            _ => [0; 3],
        };
        if !digits.iter().all(u8::is_ascii_digit) {
            return Err(self.problem(line, "Badly formed #VERSION directive."));
        }
        let [a, b, c] = digits.map(|digit| u32::from(digit - b'0'));

        // The C++ code combines the digits with | instead of +.  1.35 becomes
        // 127, for example.  Kept, because it decides which files are accepted.
        let version = (a * 100) | (b * 10) | c;

        if version < 123 {
            let number = SourceText::decode(number);
            return Err(self.problem(line, format!("Illegal #VERSION number: {number}")));
        }
        if version > self.options.engine_version {
            return Err(self.problem(line, "This version of EDGE cannot handle this DDF."));
        }
        Ok(())
    }

    fn problem(&self, line: u32, message: impl Into<String>) -> SourceProblem {
        SourceProblem {
            message: message.into(),
            source: self.source.name.clone(),
            line,
            entry: self.entry_name.clone(),
            // -AJA- 2000/03/21: determine linedata.  Ouch.
            //
            // The C++ code does this for each line, here it is only done for
            // messages.
            line_text: self.source.line(line),
        }
    }

    fn tolerate(&self, line: u32, message: impl Into<String>) -> Result<(), SourceProblem> {
        self.options.strictness.tolerate(self.problem(line, message))
    }
}
