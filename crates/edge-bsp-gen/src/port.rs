//! What the node builder needs from the outside.

mod inbound_clock_port;
mod inbound_wad_port;
mod outbound_gwa_port;
mod outbound_progress_port;

pub use inbound_clock_port::InboundClockPort;
pub use inbound_wad_port::InboundWadPort;
pub use outbound_gwa_port::OutboundGwaPort;
pub use outbound_progress_port::OutboundProgressPort;
