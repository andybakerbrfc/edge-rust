use crate::domain::{FunctionId, ScriptError};
use crate::service::NativeCall;

/// A function of the game which scripts can call.  An error stops the script.
pub type NativeFunction = Box<dyn FnMut(&mut NativeCall) -> Result<(), ScriptError>>;

/// Runs scripts (`vm_c`).
pub trait ScriptService {
    /// Scripts declare the function with the word `native`.  The name of a function in a
    /// module contains both, such as `math.floor`.  A function with the same name is
    /// replaced.
    fn add_native_function(&mut self, name: &str, function: NativeFunction);

    /// Adds the functions and variables of a script.  It can use those of earlier ones.
    /// `file_name` is only for messages.
    fn compile(&mut self, text: &[u8], file_name: &str) -> Result<(), ScriptError>;

    /// The last function with this name, in any module.
    fn find_function(&self, name: &str) -> Option<FunctionId>;

    /// Runs a function without parameters.
    fn execute(&mut self, function: FunctionId) -> Result<(), ScriptError>;
}
