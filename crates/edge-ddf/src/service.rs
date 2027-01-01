//! Reads the definitions.

mod animation_target;
mod def_lexer;
mod def_parser;
mod def_service;
mod entry_target;
mod playlist_target;
mod sound_target;
mod switch_target;
mod tokenising_def_service;
mod value_reader;

pub use def_service::DefService;
pub use tokenising_def_service::TokenisingDefService;
