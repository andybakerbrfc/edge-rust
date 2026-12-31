//! Unit tests for `src/domain/parser_options.rs`.

use edge_parse::domain::{SourceProblem, Strictness};

#[test]
fn mistakes_are_only_errors_in_strict_mode() {
    let problem = SourceProblem {
        message: "Bad".to_owned(),
        source: "A".to_owned(),
        line: 1,
        entry: None,
        line_text: None,
    };
    assert_eq!(Strictness::Strict.tolerate(problem.clone()), Err(problem.clone()));
    assert_eq!(Strictness::Warn.tolerate(problem.clone()), Ok(()));
    assert_eq!(Strictness::Silent.tolerate(problem), Ok(()));
}
