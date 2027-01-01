use edge_core::domain::SectorAppearance;

/// What is needed to draw a sector.
#[derive(Clone, Debug, PartialEq)]
pub struct Rsector {
    /// The values which the simulation has too.
    pub appearance: SectorAppearance,
    /// sky height for GL renderer
    ///
    /// `None` if the ceiling was never a sky (0 in C++).
    pub sky_height: Option<f32>,
}
