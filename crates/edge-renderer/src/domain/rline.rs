use edge_core::domain::LineAppearance;

/// What is needed to draw a line.
#[derive(Clone, Debug, PartialEq)]
pub struct Rline {
    /// The values which the simulation has too.
    pub appearance: LineAppearance,
    /// Set if already seen, thus drawn in automap. (`MLF_Mapped`)
    ///
    /// The renderer sets it when it draws the line.
    pub mapped: bool,
}
