//! Unit tests for `src/domain/surface.rs`.

use edge_core::domain::{ImageNamespace, ImageReference, SectorId, SurfaceAppearance, SurfaceEvent};

#[test]
fn a_change_without_a_difference_is_not_reported() {
    let mut surface = SurfaceAppearance::new(None);
    let changes = [
        SurfaceEvent::TranslucencyChanged(0.5),
        SurfaceEvent::MatrixChanged { x: [2.0, 0.0], y: [0.0, 1.0] },
        SurfaceEvent::MatrixChanged { x: [2.0, 0.0], y: [0.0, 2.0] },
        SurfaceEvent::OffsetChanged([8.0, 0.0]),
        SurfaceEvent::LightSourceChanged(Some(SectorId(3))),
    ];
    for change in changes {
        assert!(surface.apply(&change), "{change:?}");
        assert!(!surface.apply(&change), "{change:?}");
    }
    assert_eq!(surface.translucency, 0.5);
    assert_eq!((surface.x_matrix, surface.y_matrix), ([2.0, 0.0], [0.0, 2.0]));
    assert_eq!(surface.offset, [8.0, 0.0]);
    assert_eq!(surface.lit_by, Some(SectorId(3)));
}

#[test]
fn an_image_is_always_reported() {
    let image = ImageReference { name: "SKY".to_owned(), namespace: ImageNamespace::Flat };
    let mut surface = SurfaceAppearance::new(Some(image.clone()));
    assert!(surface.apply(&SurfaceEvent::ImageChanged(Some(image.clone()))));
    assert_eq!(surface.image, Some(image));
}
