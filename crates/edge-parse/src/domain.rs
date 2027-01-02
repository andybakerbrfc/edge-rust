//! Texts, mistakes, options and names.

mod benefit;
mod characters;
mod colour;
mod compare_name;
mod condition;
mod flags;
mod numbers;
mod parser_options;
mod scanner;
mod sound_name;
mod source_problem;
mod source_text;
mod when_appear;

pub use benefit::{BenefitText, ReadBenefit, find_ammo, find_powerup, read_benefit};
pub use characters::{is_space, starts_with_ignore_case, until_zero};
pub use colour::read_colour;
pub use compare_name::same_name;
pub use condition::read_condition;
pub use flags::{FlagChange, FlagName, find_choice, find_flag, find_user_flag};
pub use numbers::{leading_float, leading_integer, to_integer};
pub use parser_options::{ParserOptions, Strictness};
pub use scanner::Scanner;
pub use sound_name::read_sound_name;
pub use source_problem::SourceProblem;
pub use source_text::SourceText;
pub use when_appear::read_when_appear;
