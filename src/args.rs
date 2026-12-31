//! Command line arguments (was `m_argv.cc`).
//!
//! Based on the DOOM source code, Copyright (C) 1993-1996 id Software, Inc.
//! Copyright (C) 1999-2009 The EDGE Team.  GPL version 2 or later.

#![allow(non_snake_case)]

use std::ffi::{CStr, OsStr, c_char, c_int};
use std::iter::Peekable;
use std::os::unix::ffi::OsStrExt;
use std::sync::{PoisonError, RwLock};

use crate::c_text::{is_space, show, to_c};

/// The program's arguments, including those read from response files.
/// Option names ignore upper and lower case.
#[derive(Debug, Clone, Default)]
pub struct Args {
    // The C++ code keeps pointers to these, so they are never freed.
    myargv: Vec<&'static CStr>,
    /// this one is here to avoid infinite recursion of param files.
    added_parms: Vec<Vec<u8>>,
}

impl Args {
    const fn empty() -> Self {
        Self {
            myargv: Vec::new(),
            added_parms: Vec::new(),
        }
    }

    /// Initialises the CheckParm system. Only called once, by main().
    ///
    /// `defaults` is a response file whose contents go before all the other
    /// arguments.  An argument like `@file` is replaced by the contents of
    /// that file.
    pub fn M_InitArguments(
        program_args: &[Vec<u8>],
        defaults: Option<&[u8]>,
    ) -> Result<Self, String> {
        let mut args = Self::empty();
        if let Some((program, rest)) = program_args.split_first() {
            // argv[0] should always be placed before the response file.
            args.AddArgument(program, 0)?;
            if let Some(file) = defaults {
                args.M_ApplyResponseFile(file, 1)?;
            }
            // scan through the arguments
            for arg in rest {
                // add all new arguments to the end of the arg list.
                args.AddArgument(arg, args.M_GetArgCount())?;
            }
        }
        Ok(args)
    }

    /// Returns the number of program arguments.
    pub fn M_GetArgCount(&self) -> usize {
        self.myargv.len()
    }

    pub fn is_empty(&self) -> bool {
        self.myargv.is_empty()
    }

    /// Returns the wished argument.
    pub fn M_GetArgument(&self, index: usize) -> Option<&'static CStr> {
        self.myargv.get(index).copied()
    }

    /// Checks for the given parameter in the program's command line arguments.
    /// Starts at parameter prev+1, so this routine is useful if you want to
    /// check for several equal parameters (pass the last parameter number as
    /// prev).
    ///
    /// Returns the argument number (last+1 to argc-1)
    /// or `None` if not present (0 in the C++ code).
    ///
    /// -ES- 2000/01/01 Written.
    pub fn M_CheckNextParm(&self, option: &str, prev: usize) -> Option<usize> {
        (prev + 1..self.M_GetArgCount()).find(|&i| {
            self.myargv[i]
                .to_bytes()
                .eq_ignore_ascii_case(option.as_bytes())
        })
    }

    /// Checks for the given parameter
    /// in the program's command line arguments.
    /// Returns the argument number (1 to argc-1)
    /// or `None` if not present (0 in the C++ code).
    pub fn M_CheckParm(&self, option: &str) -> Option<usize> {
        self.M_CheckNextParm(option, 0)
    }

    pub fn has(&self, option: &str) -> bool {
        self.M_CheckParm(option).is_some()
    }

    /// Checks for the string in the command line, and returns the parameter after
    /// if it exists. Useful for all those parameters that look something like
    /// "-foo bar".
    pub fn M_GetParm(&self, option: &str) -> Option<&'static CStr> {
        self.M_GetArgument(self.M_CheckParm(option)? + 1)
    }

    /// Returns true if parm (prefixed with `-') is
    /// present, false if parm prefixed with `-no' is present,
    /// otherwise `None`.
    pub fn M_CheckBooleanParm(&self, name: &str) -> Option<bool> {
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
        self.myargv[start.min(self.M_GetArgCount())..]
            .iter()
            .map(|arg| arg.to_bytes())
            .take_while(|arg| arg.first() != Some(&b'-'))
    }

    /// Helper function that adds s to the argument list.
    fn AddArgument(&mut self, arg: &[u8], position: usize) -> Result<(), String> {
        if position > self.M_GetArgCount() {
            return Err(format!("Bad position for argument '{}'\n", show(arg)));
        }
        if let [b'@', file @ ..] = arg {
            // add it as a response file
            return self.M_ApplyResponseFile(file, position);
        }
        // move any parameters forward
        self.myargv
            .insert(position, Box::leak(to_c(arg).into_boxed_c_str()));
        Ok(())
    }

    /// Adds a response file
    pub fn M_ApplyResponseFile(&mut self, name: &[u8], position: usize) -> Result<(), String> {
        // check if the file has already been added
        if self.added_parms.iter().any(|file| file == name) {
            return Ok(());
        }
        let text = std::fs::read(OsStr::from_bytes(name))
            .map_err(|_| format!("Couldn't open \"{}\" for reading!", show(name)))?;

        // mark that this file has been added
        self.added_parms.push(name.to_vec());

        // add arguments from the given file
        //
        // As in the C++ code, the position moves by one for each entry, even
        // if that entry is a response file which adds several arguments.
        let mut chars = text.iter().copied().peekable();
        let mut position = position;
        while let Some(arg) = ParseOneFilename(&mut chars) {
            self.AddArgument(&arg, position)?;
            position += 1;
        }
        // unlink from list
        self.added_parms.pop();
        Ok(())
    }

    /// The arguments as text for the log, with each option and its value on
    /// one line.
    pub fn M_DebugDumpArgs(&self) -> Vec<String> {
        let mut lines = Vec::new();
        let mut i = 0;
        while i < self.M_GetArgCount() {
            let name = show(self.myargv[i].to_bytes());
            let value = self
                .M_GetArgument(i + 1)
                .filter(|next| i > 0 && next.to_bytes().first() != Some(&b'-'));
            i += if value.is_some() { 2 } else { 1 };
            let value = value.map(|v| show(v.to_bytes())).unwrap_or_default();
            lines.push(format!("  {name} {value}"));
        }
        lines
    }
}

/// The next word of a response file, or `None` at its end.  Words end at a
/// space, except inside double quotes.
///
/// -AJA- 2004/08/30: added this routine, in order to handle
/// filenames with spaces (which must be double-quoted).
fn ParseOneFilename(chars: &mut Peekable<impl Iterator<Item = u8>>) -> Option<Vec<u8>> {
    // skip whitespace
    while chars.next_if(|&c| is_space(c)).is_some() {}
    chars.peek()?;

    let mut word = Vec::new();
    let mut quoting = false;
    for c in chars {
        if c == b'"' {
            quoting = !quoting;
        } else if is_space(c) && !quoting {
            break;
        } else {
            word.push(c);
        }
    }
    Some(word)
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
    read(|args| args.M_GetParm(option))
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
    read(|args| args.M_CheckParm(&option)).map_or(0, |pos| pos as c_int)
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
    if let Some(on) = read(|args| args.M_CheckBooleanParm(&name)) {
        unsafe { *value = on != reverse };
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn M_GetArgument(index: c_int) -> *const c_char {
    usize::try_from(index)
        .ok()
        .and_then(|index| read(|args| args.M_GetArgument(index)))
        .unwrap_or(c"")
        .as_ptr()
}

#[unsafe(no_mangle)]
pub extern "C" fn M_GetArgCount() -> c_int {
    read(Args::M_GetArgCount) as c_int
}
