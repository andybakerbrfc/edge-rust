/// The names and values of `#DEFINE`.
///
/// As in the C++ code, they are never forgotten: a file can use the ones of
/// all files before it.
///
/// -AJA- 1999/09/12: Made all these static.  The variable 'defines'
///       was clashing with the one in ddf_main.c.  ARGH !
///
/// In Rust, they are returned with the script instead.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RadScriptDefineStore(Vec<(String, String)>);

impl RadScriptDefineStore {
    pub fn add(&mut self, name: String, value: String) {
        self.0.push((name, value));
    }

    /// The value of a name.  The newest one counts.
    pub fn find(&self, name: &str) -> Option<&str> {
        let define = self.0.iter().rev().find(|(n, _)| n.eq_ignore_ascii_case(name));
        define.map(|(_, value)| value.as_str())
    }
}
