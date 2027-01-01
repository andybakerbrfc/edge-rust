use log::{error, trace};

use crate::domain::ScriptError;
use crate::service::number::{equal, float_text, vector_text};
use crate::service::operation::Operation;
use crate::service::program::{Body, OFS_RETURN, Program, Statement, c_int};
use crate::service::{NativeCall, NativeFunction};

const MAX_RUNAWAY: u32 = 1000 * 1000;

const MAX_CALL_STACK: usize = 96;
const MAX_LOCAL_STACK: usize = 2048;
/// Parameters of a call are written after the last stack frame, before the size of the
/// next one is checked.
const MAX_PARAMETER_SIZE: usize = 16 * 3;

/// A function which called another one.
#[derive(Clone, Copy, Default)]
struct CallFrame {
    s: usize,
    func: usize,
}

/// The state of the running script (`execution_c`).
pub(super) struct Execution {
    /// code pointer
    s: usize,
    func: usize,

    pub(super) tracing: bool,

    stack: Vec<f64>,
    stack_depth: usize,
    call_stack: Vec<CallFrame>,
}

impl Default for Execution {
    fn default() -> Execution {
        Execution {
            s: 0,
            func: 0,
            tracing: false,
            stack: vec![0.0; MAX_LOCAL_STACK + MAX_PARAMETER_SIZE],
            stack_depth: 0,
            call_stack: Vec::new(),
        }
    }
}

impl Execution {
    pub(super) fn execute(
        &mut self,
        program: &mut Program,
        natives: &mut [NativeFunction],
        func_id: usize,
    ) -> Result<(), ScriptError> {
        // re-use the temporary string space
        program.reset_temp_strings();

        if func_id < 1 || func_id >= program.functions.len() {
            return Err(self.run_error(program, "vm_c::Execute: NULL function"));
        }
        let result = self.do_execute(program, natives, func_id);
        if result.is_err() {
            // clear the stack so SV/Host_Error can shutdown functions
            //
            // The frame of the current function stays on the stack, as in C++ (bug 34 in
            // `docs/observed-bugs.md`).
            self.call_stack.clear();
        }
        result
    }

    fn do_execute(
        &mut self,
        program: &mut Program,
        natives: &mut [NativeFunction],
        func_id: usize,
    ) -> Result<(), ScriptError> {
        let mut runaway = MAX_RUNAWAY;

        // make a stack frame
        let exit_depth = self.call_stack.len();

        self.enter_function(program, func_id)?;

        loop {
            let st = program.statements[self.s];

            if self.tracing {
                trace!("COAL: {}", program.statement_text(self.s));
            }

            runaway -= 1;
            if runaway == 0 {
                return Err(self.run_error(program, "runaway loop error"));
            }

            // move code pointer to next statement
            self.s += 1;

            // handle exotic operations here (ones which store special
            // values in the a / b / c fields of statement_t).

            match st.op {
                Operation::Null => {} // no operation

                Operation::Call => {
                    let fnum = c_int(self.operand(program, st.a)?[0]);
                    let body = match program.functions.get(fnum.max(0) as usize) {
                        Some(function) if fnum > 0 => function.body,
                        _ => return Err(self.run_error(program, "NULL function")),
                    };

                    match body {
                        Body::Native(native) => {
                            let call = (fnum as usize, st.b as usize);
                            self.enter_native(program, &mut natives[native], call)?;
                        }
                        Body::Script(_) => self.enter_function(program, fnum as usize)?,
                    }
                }

                Operation::Ret => {
                    self.leave_function(program)?;

                    // all done?
                    if self.call_stack.len() == exit_depth {
                        return Ok(());
                    }
                }

                Operation::ParmF | Operation::ParmV => {
                    let size = if st.op == Operation::ParmV { 3 } else { 1 };
                    let to = self.stack_depth
                        + program.functions[self.func].locals_end
                        + st.b as usize;
                    for i in 0..size {
                        self.stack[to + i] = self.operand(program, st.a)?[i];
                    }
                }

                Operation::IfNot => {
                    if equal(self.operand(program, st.a)?[0], 0.0) {
                        self.s = st.b as usize;
                    }
                }

                Operation::If => {
                    if !equal(self.operand(program, st.a)?[0], 0.0) {
                        self.s = st.b as usize;
                    }
                }

                Operation::Goto => self.s = st.b as usize,

                Operation::Error => {
                    let file = program.string(f64::from(st.a)).to_string_lossy();
                    let message = format!("Assertion failed @ {file}:{}", st.b);
                    return Err(self.run_error(program, &message));
                }

                Operation::MoveF => {
                    let value = self.operand(program, st.a)?[0];
                    self.set(program, st.b, value);
                }

                Operation::MoveS => {
                    // temp strings must be internalised when assigned
                    // to a global variable.
                    let value = self.operand(program, st.a)?[0];
                    self.set_string(program, st.b, value);
                }

                Operation::MoveV => {
                    let value = vector(self.operand(program, st.a)?);
                    self.set_vector(program, st.b, value);
                }

                // handle mathematical ops here
                _ => self.calculate(program, &st)?,
            }
        }
    }

    /// Calculates the value of an expression, and stores it in `c`.
    fn calculate(&mut self, program: &mut Program, st: &Statement) -> Result<(), ScriptError> {
        let a = self.operand(program, st.a)?;
        // operators with one operand have no `b`
        let b = if st.b == 0 { &[0.0; 3] } else { self.operand(program, st.b)? };

        let truth = |condition: bool| if condition { 1.0 } else { 0.0 };
        let same_vector = |a: &[f64], b: &[f64]| (0..3).all(|i| equal(a[i], b[i]));

        let value = match st.op {
            Operation::NotF | Operation::NotFnc | Operation::NotS => truth(equal(a[0], 0.0)),
            Operation::NotV => truth(same_vector(a, &[0.0; 3])),

            Operation::Inc => a[0] + 1.0,

            Operation::AddF => a[0] + b[0],
            Operation::SubF => a[0] - b[0],
            Operation::MulF => a[0] * b[0],
            // in the order which the compiler chose for C++, for the same last digit
            Operation::MulV => a[0] * b[0] + a[2] * b[2] + a[1] * b[1],

            Operation::DivF | Operation::DivV | Operation::ModF if equal(b[0], 0.0) => {
                return Err(self.run_error(program, "Division by zero"));
            }
            Operation::DivF => a[0] / b[0],
            Operation::ModF => {
                // the addition changes -0 to 0, as in C++
                let d = ((a[0] / b[0]) as f32).floor() + 0.0;
                a[0] - f64::from(d) * b[0]
            }

            Operation::PowerF => f64::from((a[0] as f32).powf(b[0] as f32)),

            Operation::Ge => truth(a[0] >= b[0]),
            Operation::Le => truth(a[0] <= b[0]),
            Operation::Gt => truth(a[0] > b[0]),
            Operation::Lt => truth(a[0] < b[0]),

            Operation::EqF | Operation::EqFnc => truth(equal(a[0], b[0])),
            Operation::NeF | Operation::NeFnc => truth(!equal(a[0], b[0])),
            Operation::EqV => truth(same_vector(a, b)),
            Operation::NeV => truth(!same_vector(a, b)),
            Operation::EqS => truth(same_string(program, a[0], b[0])),
            Operation::NeS => truth(!same_string(program, a[0], b[0])),

            Operation::And => truth(!equal(a[0], 0.0) && !equal(b[0], 0.0)),
            Operation::Or => truth(!equal(a[0], 0.0) || !equal(b[0], 0.0)),

            Operation::BitAnd => f64::from(c_int(a[0]) & c_int(b[0])),
            Operation::BitOr => f64::from(c_int(a[0]) | c_int(b[0])),

            Operation::AddS | Operation::AddSf | Operation::AddSv => {
                let mut text = program.string(a[0]).to_bytes().to_vec();
                match st.op {
                    Operation::AddS => text.extend(program.string(b[0]).to_bytes()),
                    Operation::AddSf => text.extend(float_text(b[0]).bytes()),
                    _ => text.extend(vector_text(vector(b)).bytes()),
                }
                let value = program.new_temp_string(&text);
                if program.has_too_many_temp_strings() {
                    return Err(self.run_error(program, "out of memory for strings"));
                }
                self.set_string(program, st.c, value);
                return Ok(());
            }

            // the others have a vector as result
            _ => {
                let value: [f64; 3] = std::array::from_fn(|i| match st.op {
                    Operation::AddV => a[i] + b[i],
                    Operation::SubV => a[i] - b[i],
                    Operation::MulFv => a[0] * b[i],
                    Operation::MulVf => b[0] * a[i],
                    Operation::DivV => a[i] / b[0],
                    _ => unreachable!("{} is not a calculation", st.op.name()),
                });
                self.set_vector(program, st.c, value);
                return Ok(());
            }
        };
        self.set(program, st.c, value);
        Ok(())
    }

    /// The numbers of a parameter of the current function, and all that follow.
    pub(super) fn access_param(&self, program: &Program, p: usize) -> Result<&[f64], ScriptError> {
        match program.functions[self.func].parm_ofs.get(p) {
            Some(offset) => Ok(&self.stack[self.stack_depth + offset..]),
            None => {
                let message = format!("PR_Parameter: p={p} out of range");
                Err(self.run_error(program, &message))
            }
        }
    }

    /// The numbers of a variable, and all that follow.
    ///
    /// Without a variable, C++ crashed.  This happens when the result of a function
    /// without one is used as condition.
    fn operand<'a>(&'a self, program: &'a Program, a: i32) -> Result<&'a [f64], ScriptError> {
        if a == 0 {
            return Err(self.run_error(program, "a function without result was used as value"));
        }
        Ok(if a > 0 { &program.globals[a as usize..] } else { &self.stack[self.local(a)..] })
    }

    /// The place of a local variable.
    fn local(&self, a: i32) -> usize {
        self.stack_depth + (-(a + 1)) as usize
    }

    fn set(&mut self, program: &mut Program, to: i32, value: f64) {
        if to > 0 {
            program.globals[to as usize] = value;
        } else {
            let index = self.local(to);
            self.stack[index] = value;
        }
    }

    fn set_vector(&mut self, program: &mut Program, to: i32, value: [f64; 3]) {
        if to > 0 {
            let first = to as usize;
            program.globals[first..first + 3].copy_from_slice(&value);
        } else {
            let first = self.local(to);
            self.stack[first..first + 3].copy_from_slice(&value);
        }
    }

    /// temp strings must be internalised when assigned
    /// to a global variable.
    fn set_string(&mut self, program: &mut Program, to: i32, mut value: f64) {
        if value < 0.0 && to > OFS_RETURN {
            let text = program.string(value).to_owned();
            value = program.internalise_string(text.to_bytes());
        }
        self.set(program, to, value);
    }

    fn enter_function(&mut self, program: &Program, func: usize) -> Result<(), ScriptError> {
        let new_f = &program.functions[func];
        let Body::Script(first_statement) = new_f.body else {
            // C++ crashed
            return Err(self.run_error(program, "native functions can only be called by scripts"));
        };

        // NOTE: the saved 's' value points to the instruction _after_ OP_CALL

        self.call_stack.push(CallFrame { s: self.s, func: self.func });
        if self.call_stack.len() >= MAX_CALL_STACK {
            return Err(self.run_error(program, "stack overflow"));
        }

        self.stack_depth += program.functions[self.func].locals_end;

        if self.stack_depth + new_f.locals_end >= MAX_LOCAL_STACK {
            return Err(self.run_error(program, "PR_ExecuteProgram: locals stack overflow"));
        }

        self.s = first_statement;
        self.func = func;
        Ok(())
    }

    fn leave_function(&mut self, program: &Program) -> Result<(), ScriptError> {
        let Some(frame) = self.call_stack.pop() else {
            return Err(self.run_error(program, "stack underflow"));
        };

        self.s = frame.s;
        self.func = frame.func;

        self.stack_depth -= program.functions[self.func].locals_end;
        Ok(())
    }

    /// `call` is the function and the number of arguments.
    fn enter_native(
        &mut self,
        program: &mut Program,
        native: &mut NativeFunction,
        (func, argc): (usize, usize),
    ) -> Result<(), ScriptError> {
        let old_func = self.func;
        let locals_end = program.functions[old_func].locals_end;

        self.stack_depth += locals_end;
        self.func = func;
        native(&mut NativeCall::new(program, self, argc))?;
        self.func = old_func;
        self.stack_depth -= locals_end;
        Ok(())
    }

    /// Aborts the currently executing functions
    fn run_error(&self, program: &Program, message: &str) -> ScriptError {
        error!("COAL: {message}");

        if !self.call_stack.is_empty() {
            self.stack_trace(program);
        }
        ScriptError::Run
    }

    fn stack_trace(&self, program: &Program) {
        error!("COAL: Stack Trace:");

        let current = CallFrame { s: self.s, func: self.func };
        // the first one is the caller of the script
        let callers = self.call_stack[1..].iter().rev();
        for (i, frame) in std::iter::once(&current).chain(callers).enumerate() {
            let f = &program.functions[frame.func];
            let line = program.statements.get(frame.s).map_or(0, |st| i32::from(st.line));
            error!(
                "COAL: {:<2} {}() at {}:{}",
                i + 1,
                f.name,
                f.source_file,
                f.source_line + line
            );
        }
    }
}

fn vector(values: &[f64]) -> [f64; 3] {
    [values[0], values[1], values[2]]
}

fn same_string(program: &Program, a: f64, b: f64) -> bool {
    a == b || program.string(a) == program.string(b)
}
