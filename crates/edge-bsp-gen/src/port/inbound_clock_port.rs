use crate::domain::BuildTime;

/// The time is written to the GWA file.
pub trait InboundClockPort {
    /// `None` if it is unknown.  The file then contains no time.
    fn now(&self) -> Option<BuildTime>;
}
