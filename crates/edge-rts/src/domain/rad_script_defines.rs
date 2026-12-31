/// The names and values of `#DEFINE`.
///
/// As in the C++ code, they are never forgotten: a file can use the ones of
/// all files before it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RadScriptDefines(Vec<(String, String)>);

impl RadScriptDefines {
    pub fn add(&mut self, name: String, value: String) {
        self.0.push((name, value));
    }

    /// The value of a name.  The newest one counts.
    pub fn find(&self, name: &str) -> Option<&str> {
        let define = self.0.iter().rev().find(|(n, _)| n.eq_ignore_ascii_case(name));
        define.map(|(_, value)| value.as_str())
    }
}
