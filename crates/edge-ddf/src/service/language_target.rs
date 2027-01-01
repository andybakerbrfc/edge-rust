use edge_core::domain::LanguageStore;
use edge_parse::domain::{SourceProblem, Strictness};

use crate::domain::DefFile;
use crate::service::value_reader::ValueReader;

/// Adds the texts of a file (`DDF_ReadLangs`).
///
/// This is somewhat different to most DDF reading files. In order to read the
/// language specific strings, it uses the format:
///
/// ```text
/// <RefName>=<String>;
/// ```
///
/// as opposed to the normal entry, which should be:
///
/// ```text
/// [<Refname>]
/// STRING=<string>;
/// ```
///
/// also the file suffix is LDF (Language Def File), this is to avoid confusion with
/// the oridnary DDF files. The default file is DEFAULT.LDF, which can be subbed by
/// using -lang <NameOfLangFile>.
///
/// `#CLEARALL` has no effect, as in C++: there it clears the finished list, which
/// is still empty at this point.
pub fn apply_languages(
    file: &DefFile,
    strictness: Strictness,
    languages: &mut LanguageStore,
) -> Result<(), SourceProblem> {
    let definitions = Default::default();
    for entry in &file.entries {
        let mut reader = ValueReader::new(file, entry, strictness, &definitions);
        let message = "New language entry is missing a name!";
        let name = reader.name_or(&entry.name, message, "DEAD_LANGUAGE")?;
        // Note: extension is the norm for LANGUAGES.LDF
        let language = languages.add(&name);
        for field in &entry.fields {
            let count = field.values.len();
            for (i, value) in field.values.iter().enumerate() {
                let is_last = field.finished && i + 1 == count;
                reader.go_to(value.line, i, is_last);
                if is_last {
                    languages.set_text(language, &field.name, value.text.clone());
                } else {
                    reader.tolerate("Unexpected comma `,' in LANGUAGE.LDF")?;
                }
            }
        }
    }
    Ok(())
}
