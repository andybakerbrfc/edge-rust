use std::fmt::Write;

use crate::domain::{FunctionId, ScriptError};
use crate::service::compiler::Compiler;
use crate::service::execution::Execution;
use crate::service::program::{Body, Program};
use crate::service::{NativeFunction, ScriptService};

/// Compiles scripts to simple instructions, and runs these (`real_vm_c`).
#[derive(Default)]
pub struct BytecodeScriptService {
    program: Program,
    compiler: Compiler,
    execution: Execution,
    native_names: Vec<String>,
    native_funcs: Vec<NativeFunction>,
}

impl BytecodeScriptService {
    /// The instructions of all functions, to find mistakes in the compiler
    /// (`ASM_DumpAll`).
    pub fn disassembly(&self) -> String {
        let mut text = String::new();
        for function in &self.program.functions[1..] {
            let _ = writeln!(text, "Function {}()", function.name);
            match function.body {
                Body::Native(index) => {
                    let _ = writeln!(text, "  native #{}", index + 1);
                }
                Body::Script(first) => {
                    for s in first..=function.last_statement {
                        let _ = writeln!(text, "{}", self.program.statement_text(s));
                    }
                }
            }
            text.push('\n');
        }
        text
    }

    /// Logs every instruction that is executed (`SetTrace`).
    pub fn set_trace(&mut self, enable: bool) {
        self.execution.tracing = enable;
    }
}

impl ScriptService for BytecodeScriptService {
    fn add_native_function(&mut self, name: &str, function: NativeFunction) {
        // already registered?
        match self.native_names.iter().position(|n| n == name) {
            Some(previous) => self.native_funcs[previous] = function,
            None => {
                self.native_names.push(name.to_owned());
                self.native_funcs.push(function);
            }
        }
    }

    fn compile(&mut self, text: &[u8], file_name: &str) -> Result<(), ScriptError> {
        self.compiler.compile_file(&mut self.program, &self.native_names, text, file_name)
    }

    fn find_function(&self, name: &str) -> Option<FunctionId> {
        // function #0 is the "null function"
        let index = self.program.functions.iter().rposition(|function| function.name == name)?;
        (index > 0).then_some(FunctionId(index))
    }

    fn execute(&mut self, function: FunctionId) -> Result<(), ScriptError> {
        self.execution.execute(&mut self.program, &mut self.native_funcs, function.0)
    }
}
