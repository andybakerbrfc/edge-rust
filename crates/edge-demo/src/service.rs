//! Recording a game and playing it again.

mod demo_service;
mod playback_demo_service;
mod recording_demo_service;

pub use demo_service::{DemoError, DemoService, DemoStatus};
pub use playback_demo_service::PlaybackDemoService;
pub use recording_demo_service::RecordingDemoService;
