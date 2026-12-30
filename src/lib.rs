//! The Rust half of EDGE.
//!
//! The engine is being moved here from C++ one module at a time.  Sound,
//! input and rendering stay in C++, under `cpp/`.  Gameplay must not change,
//! so each port is tested against output recorded from the original code.

pub mod random;
