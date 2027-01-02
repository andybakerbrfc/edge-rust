//! Stops showing warnings which repeat too often.

use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts how often a warning comes.  The C++ version did this with
/// `dlight_radius_warnings` in `cpp/ddf/thing.cc`.
#[derive(Default)]
pub struct RepeatLimit(AtomicUsize);

#[derive(Debug, PartialEq)]
pub enum Repeat {
    Show,
    /// Say that there are more of them.
    Summarise,
    Hide,
}

impl RepeatLimit {
    pub const fn new() -> RepeatLimit {
        RepeatLimit(AtomicUsize::new(0))
    }

    /// What to do with the next warning.
    pub fn next(&self) -> Repeat {
        match self.0.fetch_add(1, Ordering::Relaxed) {
            0..3 => Repeat::Show,
            3 => Repeat::Summarise,
            _ => Repeat::Hide,
        }
    }
}
