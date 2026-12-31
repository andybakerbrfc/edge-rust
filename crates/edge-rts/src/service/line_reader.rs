use edge_parse::domain::until_zero;

/// Longer lines are refused.
const MAXRTSLINE: usize = 2048;

/// Splits a text into lines.
pub struct LineReader<'a> {
    text: &'a [u8],
    at: usize,
}

pub struct Line {
    pub text: Vec<u8>,
    /// More than one if lines were joined with a backslash.
    pub line_count: u32,
}

/// The line is longer than `MAXRTSLINE` allows.
pub struct LineTooLong;

impl<'a> LineReader<'a> {
    pub fn new(text: &'a [u8]) -> LineReader<'a> {
        LineReader { text, at: 0 }
    }

    /// The next line, or `None` at the end (`ReadScriptLine`).
    pub fn next_line(&mut self) -> Option<Result<Line, LineTooLong>> {
        if self.at >= self.text.len() {
            return None;
        }
        let mut line = Line { text: Vec::new(), line_count: 1 };
        while let Some(&c) = self.text.get(self.at) {
            let rest = &self.text[self.at..];
            if c == b'\n' {
                // skip trailing EOLN
                self.at += 1;
                break;
            }
            // line concatenation, but not at the very end of the text
            if rest.len() > 2 && (rest.starts_with(b"\\\n") || rest.starts_with(b"\\\r\n")) {
                line.line_count += 1;
                self.at += if rest[1] == b'\n' { 2 } else { 3 };
                continue;
            }
            self.at += 1;
            // ignore carriage returns
            if c == b'\r' {
                continue;
            }
            // room for the character and the zero at the end
            if line.text.len() + 2 >= MAXRTSLINE {
                return Some(Err(LineTooLong));
            }
            line.text.push(c);
        }
        // C strings end at the first zero.
        line.text.truncate(until_zero(&line.text).len());
        Some(Ok(line))
    }
}
