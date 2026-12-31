//! Command line arguments (was `m_argv.cc`).
//!
//! Based on the DOOM source code, Copyright (C) 1993-1996 id Software, Inc.
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

use std::ffi::{CStr, OsStr, c_char, c_int};
use std::os::unix::ffi::OsStrExt;
use std::sync::{PoisonError, RwLock};

use crate::c_text::{is_space, show, to_c};

/// The program's arguments, including those read from response files.
/// Option names ignore upper and lower case.
#[derive(Debug, Clone, Default)]
pub struct Args {
    // The C++ code keeps pointers to these, so they are never freed.
    list: Vec<&'static CStr>,
}

impl Args {
    const fn empty() -> Self {
        Self { list: Vec::new() }
    }

    /// `defaults` is a response file whose contents go before all the other
    /// arguments.  An argument like `@file` is replaced by the contents of
    /// that file.
    pub fn new(program_args: &[Vec<u8>], defaults: Option<&[u8]>) -> Result<Self, String> {
        let mut args = Self::empty();
        if let Some((program, rest)) = program_args.split_first() {
            args.insert(program, 0, &mut Vec::new())?;
            if let Some(file) = defaults {
                args.apply_response_file(file, 1)?;
            }
            for arg in rest {
                args.insert(arg, args.len(), &mut Vec::new())?;
            }
        }
        Ok(args)
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn get(&self, index: usize) -> Option<&'static CStr> {
        self.list.get(index).copied()
    }

    /// Position of an option, looking only after position `prev`.
    pub fn find_after(&self, option: &str, prev: usize) -> Option<usize> {
        (prev + 1..self.len()).find(|&i| {
            self.list[i]
                .to_bytes()
                .eq_ignore_ascii_case(option.as_bytes())
        })
    }

    /// Position of an option.  Never 0, which is the program itself.
    pub fn find(&self, option: &str) -> Option<usize> {
        self.find_after(option, 0)
    }

    pub fn has(&self, option: &str) -> bool {
        self.find(option).is_some()
    }

    /// The argument which follows an option.
    pub fn value(&self, option: &str) -> Option<&'static CStr> {
        self.get(self.find(option)? + 1)
    }

    /// `Some(true)` if `-name` was given, `Some(false)` for `-noname`.
    pub fn switch(&self, name: &str) -> Option<bool> {
        if self.has(&format!("-{name}")) {
            Some(true)
        } else if self.has(&format!("-no{name}")) {
            Some(false)
        } else {
            None
        }
    }

    /// The arguments from `start` up to the next option.
    pub fn values_from(&self, start: usize) -> impl Iterator<Item = &'static [u8]> {
        self.list[start.min(self.len())..]
            .iter()
            .map(|arg| arg.to_bytes())
            .take_while(|arg| arg.first() != Some(&b'-'))
    }

    /// Inserts the arguments contained in a file.
    pub fn apply_response_file(&mut self, name: &[u8], position: usize) -> Result<(), String> {
        self.apply_nested(name, position, &mut Vec::new())
    }

    // `active` holds the files being read, to stop them including each other
    // forever.
    fn insert(
        &mut self,
        arg: &[u8],
        position: usize,
        active: &mut Vec<Vec<u8>>,
    ) -> Result<(), String> {
        if position > self.len() {
            return Err(format!("Bad position for argument '{}'\n", show(arg)));
        }
        if let [b'@', file @ ..] = arg {
            return self.apply_nested(file, position, active);
        }
        self.list
            .insert(position, Box::leak(to_c(arg).into_boxed_c_str()));
        Ok(())
    }

    fn apply_nested(
        &mut self,
        name: &[u8],
        position: usize,
        active: &mut Vec<Vec<u8>>,
    ) -> Result<(), String> {
        if active.iter().any(|file| file == name) {
            return Ok(());
        }
        let text = std::fs::read(OsStr::from_bytes(name))
            .map_err(|_| format!("Couldn't open \"{}\" for reading!", show(name)))?;

        active.push(name.to_vec());
        // As in the C++ code, the position moves by one for each entry, even
        // if that entry is a response file which adds several arguments.
        for (i, arg) in split_response_file(&text).iter().enumerate() {
            self.insert(arg, position + i, active)?;
        }
        active.pop();
        Ok(())
    }

    /// The arguments as text for the log, with each option and its value on
    /// one line.
    pub fn describe(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let mut i = 0;
        while i < self.len() {
            let name = show(self.list[i].to_bytes());
            let value = self
                .get(i + 1)
                .filter(|next| i > 0 && next.to_bytes().first() != Some(&b'-'));
            i += if value.is_some() { 2 } else { 1 };
            let value = value.map(|v| show(v.to_bytes())).unwrap_or_default();
            lines.push(format!("  {name} {value}\n"));
        }
        lines
    }
}

/// Splits at spaces, except inside double quotes.
fn split_response_file(text: &[u8]) -> Vec<Vec<u8>> {
    let mut result = Vec::new();
    let mut chars = text.iter().copied().peekable();
    loop {
        while chars.next_if(|&c| is_space(c)).is_some() {}
        if chars.peek().is_none() {
            return result;
        }
        let mut word = Vec::new();
        let mut quoting = false;
        for c in chars.by_ref() {
            if c == b'"' {
                quoting = !quoting;
            } else if is_space(c) && !quoting {
                break;
            } else {
                word.push(c);
            }
        }
        result.push(word);
    }
}

// ---- The arguments of this program ----

static ARGS: RwLock<Args> = RwLock::new(Args::empty());

/// Sets the arguments which the C++ code will see.
pub fn set_global(args: Args) {
    *ARGS.write().unwrap_or_else(PoisonError::into_inner) = args;
}

// The lock must never be held while calling C++, because that may call the
// functions below (I_Error does).
fn read<T>(f: impl FnOnce(&Args) -> T) -> T {
    f(&ARGS.read().unwrap_or_else(PoisonError::into_inner))
}

/// The value of an option of this program.
pub fn global_value(option: &str) -> Option<&'static CStr> {
    read(|args| args.value(option))
}

// ---- Interface for the C++ code (declared in cpp/src/m_argv.h) ----

/// # Safety
/// `text` must be a valid C string.
unsafe fn option_name<'a>(text: *const c_char) -> std::borrow::Cow<'a, str> {
    unsafe { CStr::from_ptr(text) }.to_string_lossy()
}

/// # Safety
/// `check` must be a valid C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn M_CheckParm(check: *const c_char) -> c_int {
    let option = unsafe { option_name(check) };
    read(|args| args.find(&option)).map_or(0, |pos| pos as c_int)
}

/// # Safety
/// `check` must be a valid C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn M_GetParm(check: *const c_char) -> *const c_char {
    let option = unsafe { option_name(check) };
    global_value(&option).map_or(std::ptr::null(), CStr::as_ptr)
}

/// # Safety
/// `parm` must be a valid C string, and `value` must point to a valid bool.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn M_CheckBooleanParm(parm: *const c_char, value: *mut bool, reverse: bool) {
    let name = unsafe { option_name(parm) };
    if let Some(on) = read(|args| args.switch(&name)) {
        unsafe { *value = on != reverse };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn M_GetArgument(index: c_int) -> *const c_char {
    usize::try_from(index)
        .ok()
        .and_then(|index| read(|args| args.get(index)))
        .unwrap_or(c"")
        .as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn M_GetArgCount() -> c_int {
    read(Args::len) as c_int
}
