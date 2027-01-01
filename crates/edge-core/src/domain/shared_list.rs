/// A list of a thing.  The engine treats it as if it belonged only to this thing.
///
/// In C++, a thing and those which use it as a template share the same linked list,
/// if it was not empty.  Adding something to one of them changes all others.  See
/// number 14 in `docs/observed-bugs.md`.  The Rust version reproduces this, and
/// `id` says which lists are the same.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedList<T> {
    pub items: Vec<T>,
    /// `None` for an empty list, which is never shared.
    pub id: Option<usize>,
}

impl<T> Default for SharedList<T> {
    fn default() -> SharedList<T> {
        SharedList { items: Vec::new(), id: None }
    }
}
