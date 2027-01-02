use std::ffi::CStr;

use crate::domain::ScriptError;
use crate::service::execution::Execution;
use crate::service::program::{OFS_RETURN, Program};

/// A call of a function of the game by a script.
///
/// The methods for parameters fail if the script declared the function with fewer.  The
/// function should then return this error.
pub struct NativeCall<'a> {
    program: &'a mut Program,
    execution: &'a mut Execution,
    argument_count: usize,
}

impl<'a> NativeCall<'a> {
    pub(super) fn new(
        program: &'a mut Program,
        execution: &'a mut Execution,
        argument_count: usize,
    ) -> NativeCall<'a> {
        NativeCall { program, execution, argument_count }
    }

    pub fn argument_count(&self) -> usize {
        self.argument_count
    }

    /// The numbers of parameter `p`, and all that follow (`AccessParam`).
    pub fn values(&self, p: usize) -> Result<&[f64], ScriptError> {
        self.execution.access_param(self.program, p)
    }

    pub fn number(&self, p: usize) -> Result<f64, ScriptError> {
        Ok(self.values(p)?[0])
    }

    pub fn vector(&self, p: usize) -> Result<[f64; 3], ScriptError> {
        let values = self.values(p)?;
        Ok([values[0], values[1], values[2]])
    }

    /// Scripts do not know the encoding of a text (`AccessParamString`).
    pub fn text(&self, p: usize) -> Result<&CStr, ScriptError> {
        let value = self.number(p)?;
        Ok(self.program.string(value))
    }

    pub fn return_number(&mut self, f: f64) {
        self.program.globals[OFS_RETURN as usize] = f;
    }

    pub fn return_vector(&mut self, v: [f64; 3]) {
        let first = OFS_RETURN as usize;
        self.program.globals[first..first + 3].copy_from_slice(&v);
    }

    pub fn return_text(&mut self, s: &[u8]) {
        let value = self.program.new_temp_string(s);
        self.return_number(value);
    }
}
