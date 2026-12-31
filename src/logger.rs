//! Sends the messages of the `log` macros to the console, `edge.log` and
//! `debug.txt`, like the messages of the C++ code.

use log::{Level, LevelFilter, Log, Metadata, Record};

use crate::bridge::{I_Debugf, I_Printf};

/// The C++ code formats a message into buffers of fixed size without
/// checking its length.  The smallest one is 1024 bytes, in `CON_Printf`.
const MAX_PIECE: usize = 1000;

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
        let message = record.args();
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
