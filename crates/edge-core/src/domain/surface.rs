use crate::domain::{ImageNamespace, SectorId};

/// The name of an image, where C++ has a pointer (`image_c *`).
///
/// A flat and a texture can have the same name, so the kind is needed too.
///
/// Different references can lead to the same image, such as `F_SKY` and `F_SKY1`.  The
/// code which loads the level must use only one of them, because references are
/// compared, for example to find the sky.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImageReference {
    pub name: String,
    pub namespace: ImageNamespace,
}

/// What the renderer needs to know of a "surface", which is either a wall part or
/// a ceiling/floor (`surface_t`).  Doesn't include position info -- that is
/// elsewhere.
///
/// Texture coordinates are computed from World coordinates via:
///
/// ```text
///   wx += offset.x
///   wy += offset.y
///
///   tx = wx * x_mat.x + wy * x_mat.y
///   ty = wx * y_mat.x + wy * y_mat.y
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceAppearance {
    pub image: Option<ImageReference>,
    /// From 0 (invisible) to 1.
    pub translucency: f32,
    // texturing matrix (usually identity)
    pub x_matrix: [f32; 2],
    pub y_matrix: [f32; 2],
    /// current offset (world coords)
    pub offset: [f32; 2],
    /// lighting override (as in BOOM).  Usually `None`.
    ///
    /// The light and the colourmap are those of this sector (`override_p`).
    pub lit_by: Option<SectorId>,
}

/// A change of a surface.
#[derive(Clone, Debug, PartialEq)]
pub enum SurfaceEvent {
    /// This is also sent if the image is the same, because the renderer then
    /// calculates the height of the sky again.
    ImageChanged(Option<ImageReference>),
    TranslucencyChanged(f32),
    MatrixChanged { x: [f32; 2], y: [f32; 2] },
    /// The texture was moved, such as in each tic if it is scrolling.
    OffsetChanged([f32; 2]),
    LightSourceChanged(Option<SectorId>),
}

impl SurfaceAppearance {
    pub fn new(image: Option<ImageReference>) -> SurfaceAppearance {
        SurfaceAppearance {
            image,
            translucency: 1.0,
            x_matrix: [1.0, 0.0],
            y_matrix: [0.0, 1.0],
            offset: [0.0; 2],
            lit_by: None,
        }
    }

    /// Makes the change.  The result is false if this makes no difference, so that
    /// there is no need to tell others.
    pub fn apply(&mut self, event: &SurfaceEvent) -> bool {
        match event {
            SurfaceEvent::ImageChanged(image) => {
                self.image.clone_from(image);
                true
            }
            SurfaceEvent::TranslucencyChanged(value) => replace(&mut self.translucency, *value),
            SurfaceEvent::MatrixChanged { x, y } => {
                replace(&mut self.x_matrix, *x) | replace(&mut self.y_matrix, *y)
            }
            SurfaceEvent::OffsetChanged(offset) => replace(&mut self.offset, *offset),
            SurfaceEvent::LightSourceChanged(sector) => replace(&mut self.lit_by, *sector),
        }
    }
}

/// The result is true if the values are different.
pub(crate) fn replace<T: PartialEq>(old: &mut T, new: T) -> bool {
    let changed = *old != new;
    *old = new;
    changed
}
