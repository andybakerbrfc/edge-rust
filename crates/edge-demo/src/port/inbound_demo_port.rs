use std::io;

use crate::domain::Demo;

/// A demo which was recorded earlier.
pub trait InboundDemoPort {
    fn read(&mut self) -> io::Result<Demo>;
}
