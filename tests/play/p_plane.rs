//! Unit tests for `src/play/p_plane.rs`.
//!
//! The gameplay tests check how planes move.

use edge::play::p_plane::{
    P_DestroyAllPlanes, P_DestroyAllSliders, P_NewActivePlane, P_NewActiveSlider, active_plane_at,
    active_plane_count, active_slider_at, active_slider_count,
};

#[test]
fn savegames_find_planes_by_their_index() {
    assert_eq!(active_plane_count(), 0);
    let planes = [P_NewActivePlane(), P_NewActivePlane()];
    assert_eq!(active_plane_count(), 2);
    assert_eq!([active_plane_at(0), active_plane_at(1)], planes);
    assert!(active_plane_at(2).is_null());
    assert!(active_plane_at(-1).is_null());

    P_DestroyAllPlanes();
    assert_eq!(active_plane_count(), 0);
    assert!(active_plane_at(0).is_null());
}

#[test]
fn savegames_find_sliders_by_their_index() {
    let sliders = [P_NewActiveSlider(), P_NewActiveSlider()];
    assert_eq!(active_slider_count(), 2);
    assert_eq!([active_slider_at(0), active_slider_at(1)], sliders);
    assert!(active_slider_at(2).is_null());

    P_DestroyAllSliders();
    assert_eq!(active_slider_count(), 0);
}
