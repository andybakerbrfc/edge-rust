//! What recording and playing need from the outside.

mod inbound_demo_port;
mod inbound_game_port;
mod outbound_demo_port;
mod outbound_game_port;

pub use inbound_demo_port::InboundDemoPort;
pub use inbound_game_port::{InboundGamePort, PendingAction};
pub use outbound_demo_port::OutboundDemoPort;
pub use outbound_game_port::OutboundGamePort;
