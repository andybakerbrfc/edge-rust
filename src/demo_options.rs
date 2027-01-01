//! Reads the options for demos from the command line.

use std::ffi::{CStr, OsStr};
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use edge_demo::domain::DemoFormat;

use crate::args::Args;
use crate::c_text::show;

/// What to do with a demo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DemoOptions {
    /// `-record <file> -record-format <text|binary>`
    Record { file: PathBuf, format: DemoFormat },
    /// `-playdemo <file>`
    Play { file: PathBuf },
}

impl DemoOptions {
    /// Returns `None` for a game without demo.  For recording, the level has to
    /// be given too, with `-warp`.
    pub fn from_args(args: &Args) -> Result<Option<Self>, String> {
        if args.has("-timedemo") {
            return Err("-timedemo is not supported: use -playdemo <file> -singletics\n".to_owned());
        }
        if args.has("-playdemo") {
            if args.has("-record") {
                return Err("-playdemo and -record exclude each other\n".to_owned());
            }
            let file = value(args, "-playdemo").ok_or("-playdemo: the file is missing\n")?;
            return Ok(Some(Self::Play { file: path(file) }));
        }
        if !args.has("-record") {
            if args.has("-record-format") {
                return Err("-record-format is only for -record <file>\n".to_owned());
            }
            return Ok(None);
        }
        let file = value(args, "-record").ok_or("-record: the name of the file is missing\n")?;
        if value(args, "-warp").is_none() {
            return Err("-record: choose the level with -warp <level>\n".to_owned());
        }
        if args.has("-loadgame") {
            return Err("-record: a demo starts with a new level, not with -loadgame\n".to_owned());
        }
        let format = value(args, "-record-format")
            .ok_or("-record: choose the format with -record-format <text|binary>\n")?;
        Ok(Some(Self::Record {
            file: path(file),
            format: show(format.to_bytes())
                .parse()
                .map_err(|e| format!("-record-format: {e}\n"))?,
        }))
    }
}

/// The value of an option.  Another option after it is not a value.
fn value(args: &Args, option: &str) -> Option<&'static CStr> {
    args.M_GetParm(option)
        .filter(|value| !value.is_empty() && !value.to_bytes().starts_with(b"-"))
}

fn path(value: &CStr) -> PathBuf {
    PathBuf::from(OsStr::from_bytes(value.to_bytes()))
}
