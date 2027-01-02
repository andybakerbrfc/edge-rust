//! Unit tests for `src/service/def_lexer.rs`.

use edge_ddf::domain::DefKind;
use edge_ddf::service::DefService;
use edge_parse::domain::Strictness;

use crate::common::{FakeDefinitions, error, fields, parse, service, source};

#[test]
fn text_in_quotes_is_not_changed() {
    assert_eq!(fields(r#"A="Hi; {you}, // \"x\"\n\\";"#), ["A=Hi; {you}, // \"x\"\n\\"]);
}

#[test]
fn each_byte_of_a_text_becomes_one_character() {
    let service = service(FakeDefinitions(DefKind::Things, Vec::new()), Strictness::Strict);
    let text = source("", b"<THINGS>[X]A=\"\xe9\xff\";");
    let file = service.parse(DefKind::Things, &text).unwrap();
    assert_eq!(file.entries[0].fields[0].values[0].text, "\u{e9}\u{ff}");
}

#[test]
fn comments_are_skipped() {
    assert_eq!(fields("A=1{ 2 {3} // \n 4 };// ;B=1;\nC=2;"), ["A=1", "C=2"]);
}

#[test]
fn after_a_backslash_a_define_never_ends() {
    // like the C++ code
    assert_eq!(fields("A=1;\n#DEFINE X 1 \\\n 2\nB=X;"), ["A=1"]);
}

#[test]
fn clear_all_is_only_allowed_before_the_first_entry() {
    assert!(parse("<THINGS>\n#CLEARALL\n[X]", Strictness::Strict).unwrap().clear_all);
    assert!(!parse("<THINGS>\n[X]", Strictness::Strict).unwrap().clear_all);
    assert_eq!(
        error("<THINGS>\n[X]\n#CLEARALL\n"),
        "#CLEARALL cannot be used inside an entry !"
    );
}

#[test]
fn a_line_can_end_in_a_text() {
    // with a warning, and the line end is lost
    assert_eq!(fields("A=\"1\n2\";"), ["A=12"]);
    assert_eq!(fields("A=\"1\\\n2\";"), ["A=1\n2"]);
}

#[test]
fn a_define_can_be_anywhere() {
    // It also removes what was read of the current name or value.
    assert_eq!(fields("A=1 #define X 5\n X;"), ["A=5"]);
    assert_eq!(fields("A=\"1 #define X 5\nX\";"), ["A=5"]);
    assert_eq!(fields("{ #DEFINE X 5\n } A=X;"), ["A=5"]);
    assert_eq!(fields("// #DEFINE X 5\n A=X;"), ["A=X"]);
}

#[test]
fn carriage_returns_in_a_define_become_spaces() {
    assert_eq!(fields("#DEFINE X 5\r\nA=X;"), ["A=5 "]);
}

#[test]
fn lines_are_counted() {
    let lines = |text: &str| -> Vec<u32> {
        let file = parse(&format!("<THINGS>[X]{text}"), Strictness::Silent).unwrap();
        file.entries[0].fields.iter().map(|field| field.values[0].line).collect()
    };
    assert_eq!(lines("A=1;\nB={\n\n}2;\nC=\"\n\";#DEFINE X 1\nD=1\n;"), [1, 4, 6, 8]);
}
