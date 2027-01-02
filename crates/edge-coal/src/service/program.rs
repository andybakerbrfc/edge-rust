use std::ffi::{CStr, CString};

use crate::service::operation::Operation;

// The first global variables are reserved.
/// Return value of a function: one number, or three for a vector.
pub(super) const OFS_RETURN: i32 = 1;
/// A zero value of any type.
pub(super) const OFS_DEFAULT: i32 = 4;
const RESERVED_GLOBALS: usize = 7;

/// How many bytes the temporary strings can have together.
const MAX_TEMP_STRINGS: usize = 256 << 20;

/// An instruction.
///
/// `a`, `b` and `c` are usually operands: a global variable if > 0.
/// when < 0, it is offset into local stack frame
#[derive(Clone, Copy)]
pub(super) struct Statement {
    pub(super) op: Operation,
    /// offset from start of function
    pub(super) line: i16,
    pub(super) a: i32,
    pub(super) b: i32,
    pub(super) c: i32,
}

/// The code of a function.
#[derive(Clone, Copy)]
pub(super) enum Body {
    /// The first instruction.
    Script(usize),
    /// The index of a function of the game.
    Native(usize),
}

pub(super) struct Function {
    pub(super) name: String,

    // where it was defined (last)
    pub(super) source_file: String,
    pub(super) source_line: i32,

    /// Where the parameters are in the stack frame.
    pub(super) parm_ofs: Vec<usize>,
    /// Size of the stack frame.
    pub(super) locals_end: usize,

    pub(super) body: Body,
    pub(super) last_statement: usize,
}

/// Everything that was compiled, and the values of the global variables.
pub(super) struct Program {
    pub(super) statements: Vec<Statement>,
    pub(super) functions: Vec<Function>,
    pub(super) globals: Vec<f64>,
    /// Strings which stay until the end.  A variable contains the index.
    strings: Vec<CString>,
    /// Strings of the function which is running.  A variable contains -(1 + index).
    temp_strings: Vec<CString>,
    temp_string_size: usize,
}

impl Default for Program {
    fn default() -> Program {
        Program {
            // statement #0 is never used
            statements: vec![Statement { op: Operation::Ret, line: 0, a: 0, b: 0, c: 0 }],
            // function #0 is the "null function"
            functions: vec![Function {
                name: String::new(),
                source_file: String::new(),
                source_line: 0,
                parm_ofs: Vec::new(),
                locals_end: 0,
                body: Body::Script(0),
                last_statement: 0,
            }],
            // global #0 is never used (equivalent to NULL)
            // global #1-#3 are reserved for function return values
            // global #4-#6 are reserved for a zero value
            globals: vec![0.0; RESERVED_GLOBALS],
            // string #0 must be the empty string
            strings: vec![CString::default()],
            temp_strings: Vec::new(),
            temp_string_size: 0,
        }
    }
}

impl Program {
    /// Returns the index.
    pub(super) fn new_global(&mut self, size: usize) -> i32 {
        let index = self.globals.len();
        self.globals.resize(index + size, 0.0);
        index as i32
    }

    /// `REF_STRING`.  A string which does not exist any more is empty.
    pub(super) fn string(&self, value: f64) -> &CStr {
        let index = c_int(value);
        let string = if index < 0 {
            self.temp_strings.get(-(index + 1) as usize)
        } else {
            self.strings.get(index as usize)
        };
        string.map_or(c"", CString::as_c_str)
    }

    /// returns an offset from the string heap
    pub(super) fn internalise_string(&mut self, new_s: &[u8]) -> f64 {
        if new_s.is_empty() {
            return 0.0;
        }
        self.strings.push(to_c_string(new_s));
        (self.strings.len() - 1) as f64
    }

    pub(super) fn new_temp_string(&mut self, text: &[u8]) -> f64 {
        if text.is_empty() {
            return 0.0;
        }
        self.temp_string_size += text.len();
        self.temp_strings.push(to_c_string(text));
        -(self.temp_strings.len() as f64)
    }

    /// re-use the temporary string space
    pub(super) fn reset_temp_strings(&mut self) {
        self.temp_strings.clear();
        self.temp_string_size = 0;
    }

    /// C++ crashed when a script made strings without end.
    pub(super) fn has_too_many_temp_strings(&self) -> bool {
        self.temp_string_size > MAX_TEMP_STRINGS
    }

    /// `PrintStatement`.  Addresses are the same as in C++, in bytes.
    pub(super) fn statement_text(&self, s: usize) -> String {
        const STATEMENT_SIZE: usize = 16;

        let st = &self.statements[s];
        let (a, b, c) = (reg_string(st.a), reg_string(st.b), reg_string(st.c));
        let target = st.b as usize * STATEMENT_SIZE;
        let operands = match st.op {
            Operation::Null | Operation::Ret | Operation::Error => String::new(),
            Operation::MoveF | Operation::MoveS | Operation::MoveV => format!("{a} -> {b}"),
            Operation::IfNot | Operation::If => format!("{a} {target:08x}"),
            Operation::Goto => format!("{target:08x}"),
            Operation::Call => format!("{a} ({})  ", st.b),
            Operation::ParmF | Operation::ParmV => format!("{a} -> future[{}]", st.b),
            Operation::NotF | Operation::NotFnc | Operation::NotV | Operation::NotS => {
                format!("{a} -> {c}")
            }
            _ => format!("{a} + {b} -> {c}"),
        };
        format!("  {:06x}: {:<9} {operands}", s * STATEMENT_SIZE, st.op.name())
    }
}

/// `RegString`
fn reg_string(value: i32) -> String {
    match value {
        OFS_RETURN => "result".to_owned(),
        OFS_DEFAULT => "default".to_owned(),
        _ if value < 0 => format!("stack[{}]", -value),
        _ => format!("glob[{}]", value * 8),
    }
}

/// Converts as C++ does on x86: a value which does not fit becomes the smallest one.
pub(super) fn c_int(value: f64) -> i32 {
    if value > -2147483649.0 && value < 2147483648.0 { value as i32 } else { i32::MIN }
}

/// A string ends at the first zero.
fn to_c_string(text: &[u8]) -> CString {
    let end = text.iter().position(|&c| c == 0).unwrap_or(text.len());
    CString::new(&text[..end]).expect("the zeros were removed")
}
