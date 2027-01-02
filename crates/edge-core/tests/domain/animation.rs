//! Unit tests for `src/domain/animation.rs`.

use edge_core::domain::{Animation, AnimationKind};

#[test]
fn a_new_animation_is_a_texture_and_lasts_8_tics() {
    let animation = Animation::new("A".to_owned());
    assert_eq!(animation.name, "A");
    assert_eq!((animation.kind, animation.speed), (AnimationKind::Texture, 8));
}
