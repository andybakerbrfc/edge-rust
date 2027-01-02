//! Sends the messages of the `log` macros to the console, `edge.log` and
//! `debug.txt`, like the messages of the C++ code.

use edge_ddf::domain::RepeatedWarning;
use log::{Level, LevelFilter, Log, Metadata, Record};

use crate::bridge::{I_Debugf, I_Printf};
use crate::repeat_limit::{Repeat, RepeatLimit};

/// The C++ code formats a message into buffers of fixed size without
/// checking its length.  The smallest one is 1024 bytes, in `CON_Printf`.
const MAX_PIECE: usize = 1000;

/// For each of `RepeatedWarning::ALL`.
static REPEATED: [RepeatLimit; RepeatedWarning::ALL.len()] =
    [const { RepeatLimit::new() }; RepeatedWarning::ALL.len()];

struct EdgeLogger;

/// Messages before this call are lost.  The console must be ready, because
/// `I_Printf` uses it.
pub fn install() {
    log::set_logger(&EdgeLogger).expect("the logger is installed only once");
    log::set_max_level(LevelFilter::Trace);
}

impl Log for EdgeLogger {
    fn enabled(&self, _: &Metadata) -> bool {
        true
    }

    fn log(&self, record: &Record) {
        let message = match repeated(record.target()) {
            Some((_, Repeat::Hide)) => return,
            Some((warning, Repeat::Summarise)) => warning.summary.to_owned(),
            Some((_, Repeat::Show)) | None => record.args().to_string(),
        };
        let (print, text): (fn(&str), String) = match record.level() {
            Level::Error => (I_Printf, format!("ERROR: {message}\n")),
            // the console shows lines with this prefix in orange
            Level::Warn => (I_Printf, format!("WARNING: {message}\n")),
            Level::Info => (I_Printf, format!("{message}\n")),
            Level::Debug | Level::Trace => (I_Debugf, format!("{message}\n")),
        };
        for_each_piece(&text, print);
    }

    // the C++ code does this after every message
    fn flush(&self) {}
}

/// Is this a warning which may come too often?
fn repeated(target: &str) -> Option<(RepeatedWarning, Repeat)> {
    let all = RepeatedWarning::ALL.into_iter().zip(&REPEATED);
    let (warning, limit) = all
        .into_iter()
        .find(|(warning, _)| warning.target == target)?;
    Some((warning, limit.next()))
}

/// Splits text which is too long for the C++ code.
fn for_each_piece(text: &str, print: fn(&str)) {
    let mut start = 0;
    let mut size = 0;
    for (i, c) in text.char_indices() {
        // I_Printf turns a newline into two characters
        let needed = if c == '\n' { 2 } else { c.len_utf8() };
        if size + needed > MAX_PIECE {
            print(&text[start..i]);
            start = i;
            size = 0;
        }
        size += needed;
    }
    print(&text[start..]);
}
