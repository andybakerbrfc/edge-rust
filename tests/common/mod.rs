//! Helpers shared by several test files.

use edge::args::Args;

/// Command line arguments, without the program name.
pub fn args(list: &[&str]) -> Args {
    let list: Vec<Vec<u8>> = std::iter::once("edge")
        .chain(list.iter().copied())
        .map(|arg| arg.as_bytes().to_vec())
        .collect();
    Args::M_InitArguments(&list, None).unwrap()
}
