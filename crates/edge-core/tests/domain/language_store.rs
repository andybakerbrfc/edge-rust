//! Unit tests for `src/domain/language_store.rs`.

use edge_core::domain::LanguageStore;

#[test]
fn a_language_is_added_once() {
    let mut languages = LanguageStore::default();
    assert_eq!((languages.add("ENGLISH"), languages.add("FRENCH")), (0, 1));
    assert_eq!(languages.add("English"), 0);
    assert_eq!(languages.names(), ["ENGLISH", "FRENCH"]);
}

#[test]
fn another_language_replaces_a_missing_text() {
    let mut languages = LanguageStore::default();
    let (english, french) = (languages.add("ENGLISH"), languages.add("FRENCH"));
    languages.set_text(english, "Yes", "yes".to_owned());
    languages.set_text(english, "Hello", "hello".to_owned());
    languages.set_text(french, "HELLO", "bonjour".to_owned());
    assert_eq!(languages.text(Some(french), "hello"), "bonjour");
    assert_eq!(languages.text(Some(french), "yes"), "yes");
    assert_eq!(languages.own_text(french, "Hello"), Some("bonjour"));
    assert_eq!(languages.own_text(french, "yes"), None);
    assert_eq!(languages.text(Some(french), "NoSuchText"), "NoSuchText");
    assert_eq!(languages.references(), ["hello", "yes"]);
    assert!(languages.has_text("HeLLo") && !languages.has_text("x"));
}
