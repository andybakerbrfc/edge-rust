//! The Rust half of EDGE.
//!
//! The engine is being moved here from C++ one module at a time.  Sound,
//! input and rendering stay in C++, under `cpp/`.  Gameplay must not change,
//! so each port is tested against output recorded from the original code.

pub mod args;
mod bridge;
pub mod c_text;
mod coal;
mod demo;
pub mod demo_options;
pub mod directories;
pub mod engine;
pub mod game_files;
mod logger;
mod node_builder;
pub mod path;
pub mod random;
pub mod settings;
