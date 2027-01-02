/// Directions (`dirtype_e`)
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum MoveDirection {
    #[default]
    East,
    NorthEast,
    North,
    NorthWest,
    West,
    SouthWest,
    South,
    SouthEast,

    /// `DI_NODIR`
    None,

    // The object follows a path of an RTS script:
    SlowTurn,
    FastTurn,
    Walking,
    Evasive,
}
