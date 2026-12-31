/// Compare two names. This is like stricmp(), except that spaces
/// and underscors are ignored for comparison purposes.
/// (`DDF_CompareName`, when it returns 0)
///
/// -AJA- 1999/09/11: written.
pub fn same_name(a: &str, b: &str) -> bool {
    let letters = |name: &str| {
        name.bytes()
            .filter(|c| !matches!(c, b' ' | b'_'))
            .map(|c| c.to_ascii_uppercase())
            .collect::<Vec<u8>>()
    };
    letters(a) == letters(b)
}
