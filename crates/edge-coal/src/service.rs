//! Compiling and running scripts.

mod bytecode_script_service;
mod compiler;
mod execution;
mod lexer;
mod native_call;
mod number;
mod operation;
mod program;
mod script_service;
mod script_type;

pub use bytecode_script_service::BytecodeScriptService;
pub use native_call::NativeCall;
pub use script_service::{NativeFunction, ScriptService};
