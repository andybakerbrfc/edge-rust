use edge_parse::domain::SourceText;

use crate::domain::DefKind;

/// The contents of one DDF file or lump.
///
/// Reading a file changes nothing else.  `DefService::apply` uses the result to
/// change the definitions of the game:
///
/// 1. It forgets the earlier definitions of this kind, if `clear_all` is set.
/// 2. It goes through the entries in their order: it extends the definition with
///    this name if `extends` is set, and otherwise replaces it or adds a new one.
/// 3. It sets the fields of each entry in their order.
#[derive(Clone, Debug, PartialEq)]
pub struct DefFile {
    pub kind: DefKind,
    /// For messages about mistakes in the values.
    pub source: SourceText,
    /// The file contains `#CLEARALL`: forget all earlier definitions of this
    /// kind before using the entries.
    pub clear_all: bool,
    pub entries: Vec<DefEntry>,
}

/// One definition: `[NAME]` and the fields below it.
#[derive(Clone, Debug, PartialEq)]
pub struct DefEntry {
    /// In upper case, without white space and `++`.
    pub name: String,
    /// The name started with `++`: extend an existing entry instead of
    /// replacing it.
    pub extends: bool,
    pub line: u32,
    pub fields: Vec<DefField>,
}

/// `NAME = value, value, ...;`
#[derive(Clone, Debug, PartialEq)]
pub struct DefField {
    /// In upper case, without white space.
    pub name: String,
    pub values: Vec<DefValue>,
    /// False if the file ended before the `;`.  The value which was being read
    /// is then missing.
    pub finished: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DefValue {
    /// In upper case and without white space, except text in quotes.  Each
    /// character is one byte of the file, see
    /// [`SourceText::decode`].
    pub text: String,
    /// The line where the value ends.
    pub line: u32,
}
