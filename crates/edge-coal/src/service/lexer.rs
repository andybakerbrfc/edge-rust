use log::error;

use crate::service::script_type::TypeId;

/// A mistake in a script.  The message is already in the log.
pub(super) struct ParseError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TokenType {
    /// end of file reached
    Eof,
    /// an alphanumeric name token
    Name,
    /// code punctuation
    Punct,
    /// string, float, vector
    Literal,
    /// an error occured (so get next token)
    Error,
}

/// The value of a literal token.
#[derive(Clone, PartialEq)]
pub(super) enum Literal {
    String(Vec<u8>),
    Float(f64),
    Vector([f64; 3]),
}

impl Literal {
    pub(super) fn type_id(&self) -> TypeId {
        match self {
            Literal::String(_) => TypeId::STRING,
            Literal::Float(_) => TypeId::FLOAT,
            Literal::Vector(_) => TypeId::VECTOR,
        }
    }
}

// longer symbols must be before a shorter partial match
const PUNCTUATION: [&str; 33] = [
    "&&", "||", "<=", ">=", "==", "!=", "++", "--", "...", "..", //
    ":", ";", ",", "!", //
    "*", "/", "%", "^", "(", ")", "-", "+", "=", //
    "[", "]", "{", "}", ".", "<", ">", "#", "&", "|",
];

/// Divides a script into tokens.
pub(super) struct Lexer {
    text: Vec<u8>,
    pub(super) source_file: String,
    pub(super) source_line: i32,

    /// current parsing position
    parse_p: usize,

    /// fol = first on line
    fol_level: u32,

    // current token (from `next`)
    /// The text of the token.  A string has no quotes, so that it can be mistaken for a
    /// symbol, as in C++ (bug 32 in `docs/observed-bugs.md`).
    pub(super) token_buf: Vec<u8>,
    pub(super) token_type: TokenType,
    pub(super) token_is_first: bool,
    /// Only valid for `TokenType::Literal`.
    pub(super) literal: Literal,
}

impl Lexer {
    pub(super) fn new(text: &[u8], source_file: &str) -> Lexer {
        // a zero is the end
        let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
        Lexer {
            text: text[..end].to_vec(),
            source_file: source_file.to_owned(),
            source_line: 1,
            parse_p: 0,
            fol_level: 0,
            token_buf: Vec::new(),
            token_type: TokenType::Eof,
            token_is_first: false,
            literal: Literal::Float(0.0),
        }
    }

    /// Aborts the current function parse (`CompileError`).
    pub(super) fn error(&self, message: &str) -> ParseError {
        error!("COAL: {}:{}: {message}", self.source_file, self.source_line);
        ParseError
    }

    pub(super) fn token_text(&self) -> String {
        String::from_utf8_lossy(&self.token_buf).into_owned()
    }

    /// The character at an offset from the current position.  Zero after the end.
    fn peek(&self, offset: usize) -> u8 {
        self.text.get(self.parse_p + offset).copied().unwrap_or(0)
    }

    fn take(&mut self) -> u8 {
        let c = self.peek(0);
        self.parse_p += 1;
        c
    }

    fn new_line(&mut self) {
        // Called when the current character is '\n'

        self.source_line += 1;
        self.fol_level = 0;
    }

    /// Parse the next token in the file.
    /// Sets token_type and token_buf, and possibly the literal field
    pub(super) fn next(&mut self) -> Result<(), ParseError> {
        self.skip_whitespace();

        self.token_buf.clear();
        self.token_is_first = self.fol_level == 0;

        self.fol_level += 1;

        match self.peek(0) {
            0 => {
                self.token_type = TokenType::Eof;
                self.token_buf.extend(b"(EOF)");
                Ok(())
            }

            // handle quoted strings as a unit
            b'"' => self.lex_string(),

            // handle quoted vectors as a unit
            b'\'' => self.lex_vector(),

            // if the first character is a valid identifier, parse until a non-id
            // character is reached
            c if c.is_ascii_digit() || (c == b'-' && self.peek(1).is_ascii_digit()) => {
                let value = self.lex_number();
                self.token_type = TokenType::Literal;
                self.literal = Literal::Float(value);
                Ok(())
            }

            c if c.is_ascii_alphabetic() || c == b'_' => {
                self.lex_name();
                Ok(())
            }

            // parse symbol strings until a non-symbol is found
            _ => self.lex_punctuation(),
        }
    }

    fn skip_whitespace(&mut self) {
        loop {
            // skip whitespace
            loop {
                let c = self.peek(0);
                // characters outside ASCII are negative in C++
                if c > b' ' && c.is_ascii() {
                    break;
                }
                if c == 0 {
                    return; // end of file?
                }
                if c == b'\n' {
                    self.new_line();
                }
                self.parse_p += 1;
            }

            // skip // comments
            if self.peek(0) == b'/' && self.peek(1) == b'/' {
                while self.peek(0) != 0 && self.peek(0) != b'\n' {
                    self.parse_p += 1;
                }

                self.new_line();

                self.parse_p += 1;
                continue;
            }

            // skip /* */ comments
            if self.peek(0) == b'/' && self.peek(1) == b'*' {
                loop {
                    self.parse_p += 1;

                    if self.peek(0) == b'\n' {
                        self.new_line();
                    }

                    if self.peek(1) == 0 {
                        return;
                    }

                    if self.text[self.parse_p - 1] == b'*' && self.peek(0) == b'/' {
                        break;
                    }
                }

                self.parse_p += 1;
                continue;
            }

            break; // a real character has been found
        }
    }

    /// Parses a quoted string
    fn lex_string(&mut self) -> Result<(), ParseError> {
        self.parse_p += 1;

        loop {
            let mut c = self.take();
            if c == 0 || c == b'\n' {
                return Err(self.error("unfinished string"));
            }

            if c == b'\\' {
                // escape char
                c = self.take();
                if !(b' '..=b'~').contains(&c) {
                    return Err(self.error("bad escape in string"));
                }

                c = match c {
                    b'n' => b'\n',
                    b'"' => b'"',
                    _ => {
                        let message = format!("unknown escape char: {}", char::from(c));
                        return Err(self.error(&message));
                    }
                };
            } else if c == b'"' {
                self.token_type = TokenType::Literal;
                self.literal = Literal::String(self.token_buf.clone());
                return Ok(());
            }

            self.token_buf.push(c);
        }
    }

    /// The first character can be anything.  The result has the precision of `f32`.
    fn lex_number(&mut self) -> f64 {
        self.token_buf.clear();
        loop {
            let c = self.take();
            self.token_buf.push(c);
            let c = self.peek(0);
            if !c.is_ascii_digit() && c != b'.' {
                break;
            }
        }
        f64::from(number(&self.token_buf) as f32)
    }

    /// Parses a single quoted vector
    fn lex_vector(&mut self) -> Result<(), ParseError> {
        self.parse_p += 1;
        self.token_type = TokenType::Literal;

        let mut value = [0.0; 3];
        for number in &mut value {
            // FIXME: check for digits etc!

            *number = self.lex_number();

            while is_space(self.peek(0)) && self.peek(0) != b'\n' {
                self.parse_p += 1;
            }
        }
        self.literal = Literal::Vector(value);

        if self.peek(0) != b'\'' {
            return Err(self.error("bad vector"));
        }

        self.parse_p += 1;
        Ok(())
    }

    /// Parses an identifier
    fn lex_name(&mut self) {
        while self.peek(0).is_ascii_alphanumeric() || self.peek(0) == b'_' {
            let c = self.take();
            self.token_buf.push(c);
        }
        self.token_type = TokenType::Name;
    }

    fn lex_punctuation(&mut self) -> Result<(), ParseError> {
        self.token_type = TokenType::Punct;

        let rest = &self.text[self.parse_p..];
        match PUNCTUATION.iter().find(|symbol| rest.starts_with(symbol.as_bytes())) {
            Some(symbol) => {
                // found it
                self.token_buf.extend(symbol.bytes());
                self.parse_p += symbol.len();
                Ok(())
            }
            None => {
                let message = format!("unknown punctuation: {}", char::from(self.peek(0)));
                Err(self.error(&message))
            }
        }
    }

    pub(super) fn is(&self, text: &str) -> bool {
        self.token_buf == text.as_bytes()
    }

    /// Issues an error if the current token isn't what we want.
    /// On success, automatically skips to the next token.
    pub(super) fn expect(&mut self, text: &str) -> Result<(), ParseError> {
        if !self.is(text) {
            return Err(self.error(&format!("expected {text} got {}", self.token_text())));
        }

        self.next()
    }

    /// Checks that the current token matches what we want
    /// (which can be a keyword or symbol).
    ///
    /// Returns true on a match (skipping to the next token),
    /// otherwise returns false and does nothing.
    pub(super) fn check(&mut self, text: &str) -> Result<bool, ParseError> {
        if !self.is(text) {
            return Ok(false);
        }

        self.next()?;
        Ok(true)
    }

    /// ERROR RECOVERY
    ///
    /// This is very simple, we just jump to the end of the line.
    /// The error may have occured inside a string, making checks for
    /// other stuff (like semicolons and comments) unreliable.
    ///
    /// We cannot use `next` here because it can return another
    /// error.
    pub(super) fn skip_past_error(&mut self) {
        while self.peek(0) != 0 && self.peek(0) != b'\n' {
            self.parse_p += 1;
        }

        self.token_type = TokenType::Error;
        self.token_buf.clear();
        self.token_is_first = false;
    }
}

/// `isspace`
fn is_space(c: u8) -> bool {
    c == b' ' || (b'\t'..=b'\r').contains(&c)
}

/// The number at the start of a text, or zero (`atof`).  Exponents cannot occur here.
fn number(text: &[u8]) -> f64 {
    let start = text.iter().position(|&c| !is_space(c)).unwrap_or(text.len());
    let text = &text[start..];
    let sign = usize::from(matches!(text.first(), Some(b'+' | b'-')));
    let mut has_dot = false;
    let length = text[sign..]
        .iter()
        .take_while(|&&c| {
            c.is_ascii_digit() || (c == b'.' && !std::mem::replace(&mut has_dot, true))
        })
        .count();
    let number = std::str::from_utf8(&text[..sign + length]).unwrap_or_default();
    // fails if there are no digits
    number.parse().unwrap_or(0.0)
}
