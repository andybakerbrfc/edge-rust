use std::collections::BTreeMap;

/// The texts of the game in all languages (`language_c`).
///
/// 1998/10/29 -KM- Allow cmd line selection of language.
///
/// The C++ version collected the texts in a binary tree (`ddf_bi_lang_c`), and
/// copied them to lists when everything was loaded.  Rust needs one map:
///
/// A linked list + binary tree is wasteful, but speed efficent and
/// avoids stack overflow issues that may occur
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LanguageStore {
    /// The names, in the order in which they were first defined.
    names: Vec<String>,
    /// The texts by the name of the text in lower case, and then by the position
    /// of the language in `names`.
    texts: BTreeMap<String, BTreeMap<usize, String>>,
}

impl LanguageStore {
    pub fn names(&self) -> &[String] {
        &self.names
    }

    /// The position of a language with exactly this name, except for upper and
    /// lower case.  Adds it if there is none (`ddf_bi_lang_c::AddLanguage`).
    pub fn add(&mut self, name: &str) -> usize {
        // Look for an existing language entry if one exists
        let old = self.names.iter().position(|old| old.eq_ignore_ascii_case(name));
        // Setup the current language index, adding the new entry if needs be
        old.unwrap_or_else(|| {
            self.names.push(name.to_owned());
            self.names.len() - 1
        })
    }

    /// Adds or replaces a text (`ddf_bi_lang_c::AddLangNode`).
    pub fn set_text(&mut self, language: usize, reference: &str, text: String) {
        // Check to see if the language id matches, if it does then
        // replace the entry, else add the node.
        self.texts.entry(reference.to_ascii_lowercase()).or_default().insert(language, text);
    }

    /// The names of all texts, in lower case and sorted.
    pub fn references(&self) -> Vec<&str> {
        self.texts.keys().map(String::as_str).collect()
    }

    /// There is a text with this name in at least one language
    /// (`language_c::IsValidRef`).
    pub fn has_text(&self, reference: &str) -> bool {
        self.texts.contains_key(&reference.to_ascii_lowercase())
    }

    /// The text with this name in this language, without looking at other languages.
    pub fn own_text(&self, language: usize, reference: &str) -> Option<&str> {
        self.texts.get(&reference.to_ascii_lowercase())?.get(&language).map(String::as_str)
    }

    /// The text with this name.  If it is missing in this language, the first
    /// other one which has it is used, and otherwise the name itself
    /// (`language_c::operator[]`).
    pub fn text<'a>(&'a self, language: Option<usize>, reference: &'a str) -> &'a str {
        let Some(language) = language.filter(|&i| i < self.names.len()) else {
            return reference; // -AJA- preserve old behaviour
        };
        let Some(texts) = self.texts.get(&reference.to_ascii_lowercase()) else {
            return reference; // -AJA- preserve old behaviour
        };
        // Look through other language definitions is one does not exist
        texts.get(&language).or_else(|| texts.values().next()).map_or(reference, String::as_str)
    }
}
