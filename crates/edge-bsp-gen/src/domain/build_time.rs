use std::fmt;

/// The local time at which the nodes were built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuildTime {
    pub year: i32,
    /// 1 to 12.
    pub month: i32,
    pub day: i32,
    pub hour: i32,
    pub minute: i32,
    pub second: i32,
}

/// As in `UtilTimeString`.  The last four digits are always zero.
impl fmt::Display for BuildTime {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let BuildTime { year, month, day, hour, minute, second } = self;
        write!(f, "{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02}.0000")
    }
}
