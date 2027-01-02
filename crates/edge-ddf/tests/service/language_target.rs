//! Unit tests for `src/service/language_target.rs`.

use edge_ddf::domain::DefKind;

use crate::common::load;

#[test]
fn every_field_is_a_text() {
    let definitions = load(&[
        (DefKind::Languages, "[ENGLISH] Hello=\"hello\"; Bye=\"bye\";"),
        (DefKind::Languages, "[FRENCH] Hello=\"bonjour\"; [ENGLISH] Bye=\"see you\";"),
    ]);
    let languages = &definitions.languages;
    assert_eq!(languages.names(), ["ENGLISH", "FRENCH"]);
    assert_eq!(languages.text(Some(1), "Hello"), "bonjour");
    assert_eq!(languages.text(Some(0), "Hello"), "hello");
    assert_eq!(languages.text(Some(0), "Bye"), "see you");
}
