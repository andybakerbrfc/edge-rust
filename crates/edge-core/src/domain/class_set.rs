/// a bitset is a set of named bits, from `A' to `Z' (`bitset_t`).  They are
/// classes of attacks, or sides in a fight.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ClassSet(pub i32);

impl ClassSet {
    /// `BITSET_EMPTY`
    pub const EMPTY: ClassSet = ClassSet(0);
    /// `BITSET_FULL`
    pub const FULL: ClassSet = ClassSet(0x7fff_ffff);

    /// Adds the classes from `first` to `last`, which are letters from A to Z.
    pub fn insert_range(&mut self, first: u8, last: u8) {
        for letter in first..=last {
            self.0 |= 1 << (letter - b'A');
        }
    }

    pub fn contains(self, letter: u8) -> bool {
        self.0 & (1 << (letter - b'A')) != 0
    }
}
