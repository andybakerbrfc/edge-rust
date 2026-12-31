//! Texts, mistakes, options and names.

mod characters;
mod compare_name;
mod numbers;
mod parser_options;
mod source_problem;
mod source_text;

pub use characters::{is_space, starts_with_ignore_case, until_zero};
pub use compare_name::same_name;
pub use numbers::{leading_float, leading_integer};
pub use parser_options::{ParserOptions, Strictness};
pub use source_problem::SourceProblem;
pub use source_text::SourceText;
