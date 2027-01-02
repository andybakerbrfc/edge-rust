//! Unit tests for `src/domain/source_text.rs`.

use edge_parse::domain::SourceText;

#[test]
fn each_byte_becomes_one_character() {
    assert_eq!(SourceText::decode(b"a\xe9"), "a\u{e9}");
}

#[test]
fn lines_are_counted_from_one() {
    let source = SourceText { name: String::new(), text: b"a\r\n\nb\0c".to_vec() };
    let lines: Vec<_> = (0..5).map(|number| source.line(number)).collect();
    assert_eq!(lines, [None, Some("a".to_owned()), None, Some("b".to_owned()), None]);
}
