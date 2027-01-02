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
mod def_export;
pub mod demo_options;
pub mod directories;
pub mod engine;
pub mod game_files;
mod logger;
pub mod m_bbox;
pub mod m_math;
mod node_builder;
pub mod path;
pub mod play;
pub mod random;
pub mod repeat_limit;
mod script_export;
pub mod settings;
pub mod w_ddf;
pub mod w_rts;
pub mod w_wad;
