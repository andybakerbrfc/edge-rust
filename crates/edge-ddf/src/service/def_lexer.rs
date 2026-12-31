use edge_parse::domain::{SourceText, is_space, starts_with_ignore_case, until_zero};

const DEFINE: &[u8] = b"#DEFINE";

/// Characters which are a token of their own.
const SYMBOLS: &[u8] = b"<>[]=;,()\"{}";

#[derive(Debug, PartialEq)]
pub enum Token<'a> {
    /// Characters without white space and [`SYMBOLS`] between them.
    Word(&'a [u8]),
    /// One of [`SYMBOLS`].  A `}` is always a mistake: the others belong to
    /// comments, which are not returned.
    Symbol(u8),

    /// A part of a text in quotes.
    Text(Vec<u8>),
    /// A line ends in a text in quotes, which is a mistake.
    LineEndInText,

    /// `#DEFINE name value`
    Define { name: &'a [u8], value: Vec<u8> },
    /// A `#DEFINE` without a value.
    UnfinishedDefine { name: &'a [u8] },
    /// `#CLEARALL`
    ClearAll,
    /// `#VERSION`, and the rest of its line.
    Version(&'a [u8]),

    End,
    /// The file ends in a comment.
    EndInComment,
}

/// A token, and the line where it starts.
#[derive(Debug, PartialEq)]
pub struct Lexeme<'a> {
    pub token: Token<'a>,
    pub line: u32,
}

/// Splits a text into tokens.  It removes white space and comments, and finds
/// directives.
///
/// Tokens are read one at a time, because only the parser knows where a `"`
/// starts a text: only in the value of a field.
pub struct DefLexer<'a> {
    text: &'a [u8],
    at: usize,
    line: u32,
    comment_level: u32,
    /// -ACB- 1998/08/11 Used for detecting formatting in a string
    format_char: bool,
}

impl<'a> DefLexer<'a> {
    pub fn new(source: &'a SourceText) -> DefLexer<'a> {
        DefLexer { text: &source.text, at: 0, line: 1, comment_level: 0, format_char: false }
    }

    /// The next token outside of quotes.
    pub fn next_token(&mut self) -> Lexeme<'a> {
        loop {
            let rest = self.rest();
            let Some(&character) = rest.first() else {
                let in_comment = self.comment_level > 0;
                return self.lexeme(if in_comment { Token::EndInComment } else { Token::End });
            };
            if starts_with_ignore_case(rest, DEFINE) {
                return self.define();
            }

            // -AJA- 1999/10/27: Not the greatest place for it, but detect //
            //       comments here and ignore them.  Ow the pain of long
            //       identifier names...  Ow the pain of &memfile[size] :-)
            if self.comment_level == 0 && rest.starts_with(b"//") {
                self.at += rest.iter().position(|&c| c == b'\n').unwrap_or(rest.len());
                continue;
            }

            match character {
                b'\n' => {
                    if let Some(directive) = self.end_line() {
                        return directive;
                    }
                }
                // -AJA- 1999/10/02 Recursive { } comments.
                b'{' => {
                    self.comment_level += 1;
                    self.at += 1;
                }
                b'}' if self.comment_level > 0 => {
                    self.comment_level -= 1;
                    self.at += 1;
                }
                _ if self.comment_level > 0 || is_space(character) => self.at += 1,
                _ if SYMBOLS.contains(&character) => {
                    self.at += 1;
                    return self.lexeme(Token::Symbol(character));
                }
                _ => {
                    let is_end = |&i: &usize| {
                        is_space(rest[i])
                            || SYMBOLS.contains(&rest[i])
                            || rest[i..].starts_with(b"//")
                            || starts_with_ignore_case(&rest[i..], DEFINE)
                    };
                    let length = (1..rest.len()).find(is_end).unwrap_or(rest.len());
                    self.at += length;
                    return self.lexeme(Token::Word(&rest[..length]));
                }
            }
        }
    }

    /// The next token after a `"`: `Text`, `LineEndInText`, a directive, `End`,
    /// or the symbol `"` at the end of the text.
    ///
    /// -ACB- 1998/08/10 New string handling
    /// -KM- 1999/01/29 Fixed nasty bug where \" would be recognised as
    ///  string end over quote mark.  One of the level text used this.
    pub fn next_in_text(&mut self) -> Lexeme<'a> {
        let mut text = Vec::new();
        loop {
            let rest = self.rest();
            let is_define = starts_with_ignore_case(rest, DEFINE);
            let character = rest.first().copied();

            // These are tokens of their own, so return the text before them
            // first.
            let is_end = match character {
                None | Some(b'\n') => true,
                Some(b'"') => !self.format_char,
                _ => is_define,
            };
            if is_end && !text.is_empty() {
                return self.lexeme(Token::Text(text));
            }

            match character {
                None => return self.lexeme(Token::End),
                Some(_) if is_define => return self.define(),
                Some(b'\n') => {
                    let line = self.line;
                    if let Some(directive) = self.end_line() {
                        return directive;
                    }
                    if !self.format_char {
                        return Lexeme { token: Token::LineEndInText, line };
                    }
                    self.format_char = false;
                    text.push(b'\n');
                }
                Some(character) => {
                    self.at += 1;
                    if self.format_char {
                        self.format_char = false;
                        text.push(match character {
                            // -ACB- 1998/08/11 Formatting check: Carriage-return.
                            b'n' => b'\n',
                            // -KM- 1998/10/29 Also recognise quote
                            // -ACB- 1999/11/24 Double backslash means directory
                            // -ACB- 1999/11/24 Any other characters are treated in the norm
                            _ => character,
                        });
                        continue;
                    }
                    match character {
                        // check for formatting char in a string
                        b'\\' => self.format_char = true,
                        b'"' => return self.lexeme(Token::Symbol(b'"')),
                        // -KM- 1998/10/29 Removed ascii check, allow foreign characters (?)
                        // -ES- HEY! Swedish is not foreign!
                        _ => text.push(character),
                    }
                }
            }
        }
    }

    fn rest(&self) -> &'a [u8] {
        &self.text[self.at..]
    }

    fn lexeme(&self, token: Token<'a>) -> Lexeme<'a> {
        Lexeme { token, line: self.line }
    }

    /// Goes to the next line, and returns a directive at its start.
    ///
    /// -AJA- 2001/05/21: handle directives (lines beginning with #).
    /// This code is more hackitude -- to be fixed when the whole
    /// parsing code gets the overhaul it needs.
    fn end_line(&mut self) -> Option<Lexeme<'a>> {
        self.at += 1;
        self.line += 1;

        let rest = self.rest();
        let length = rest.iter().position(|c| matches!(c, b'\n' | b'\r')).unwrap_or(rest.len());
        let line = &rest[..length];
        let token = if starts_with_ignore_case(line, b"#CLEARALL") {
            Token::ClearAll
        } else if starts_with_ignore_case(line, b"#VERSION") {
            Token::Version(&line[8..])
        } else {
            return None;
        };
        self.at += length;
        Some(self.lexeme(token))
    }

    /// Reads `#DEFINE name value`.  The name ends at a space, and the value at
    /// the end of the line.
    ///
    /// -KM- 1998/12/16 Added #define command to ddf files.
    fn define(&mut self) -> Lexeme<'a> {
        let line = self.line;
        let start = self.at;
        let rest = self.rest();
        let rest = &rest[rest.len().min(DEFINE.len() + 1)..];

        let Some(name_length) = rest.iter().position(|&c| c == b' ') else {
            self.at = self.text.len();
            self.count_lines(start);
            let name = until_zero(rest);
            return Lexeme { token: Token::UnfinishedDefine { name }, line };
        };
        let name = until_zero(&rest[..name_length]);
        let rest = &rest[name_length + 1..];

        // As in the C++ code, no line end counts after a backslash, not only
        // the next one.  The value then contains the rest of the file.
        let mut backslash = false;
        let is_end = |&c: &u8| {
            backslash |= c == b'\\';
            c == b'\n' && !backslash
        };
        let length = rest.iter().position(is_end).unwrap_or(rest.len());
        let value = until_zero(&rest[..length]);
        let value = value.iter().map(|&c| if c == b'\r' { b' ' } else { c }).collect();

        self.at = (self.text.len() - rest.len() + length + 1).min(self.text.len());
        self.count_lines(start);
        Lexeme { token: Token::Define { name, value }, line }
    }

    /// Counts the lines since a position.
    fn count_lines(&mut self, start: usize) {
        self.line += self.text[start..self.at].iter().filter(|&&c| c == b'\n').count() as u32;
    }
}
