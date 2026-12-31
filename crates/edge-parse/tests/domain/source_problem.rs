//! Unit tests for `src/domain/source_problem.rs`.

use edge_parse::domain::SourceProblem;

#[test]
fn the_message_says_where_the_mistake_is() {
    let mut problem = SourceProblem {
        message: "Bad".to_owned(),
        source: "DDFTHING".to_owned(),
        line: 3,
        entry: None,
        line_text: None,
    };
    let start = "Bad\nError occurred near line 3 of DDFTHING";
    assert_eq!(problem.to_string(), start);
    problem.entry = Some("[IMP]".to_owned());
    problem.line_text = Some("A=1".to_owned());
    let end = "\nError occurred in entry: [IMP]\nLine contents: A=1";
    assert_eq!(problem.to_string(), format!("{start}{end}"));
}
