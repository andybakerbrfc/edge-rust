use crate::domain::BuildTime;
use crate::port::InboundClockPort;

/// The clock of the system, in the time zone of the user.
pub struct SystemClockAdapter;

impl InboundClockPort for SystemClockAdapter {
    #[cfg(unix)]
    fn now(&self) -> Option<BuildTime> {
        // SAFETY: both functions only write to the variables given to them.  All fields
        // of `tm` may be zero.
        let calend_time = unsafe {
            let mut epoch_time: libc::time_t = 0;
            if libc::time(&mut epoch_time) == -1 {
                return None;
            }
            let mut calend_time: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&epoch_time, &mut calend_time).is_null() {
                return None;
            }
            calend_time
        };
        Some(BuildTime {
            year: calend_time.tm_year + 1900,
            month: calend_time.tm_mon + 1,
            day: calend_time.tm_mday,
            hour: calend_time.tm_hour,
            minute: calend_time.tm_min,
            second: calend_time.tm_sec,
        })
    }

    /// EDGE is only built for Linux for now (`build.rs`).
    #[cfg(not(unix))]
    fn now(&self) -> Option<BuildTime> {
        None
    }
}
