//! Unit tests for `src/domain/thing_type.rs`.

use edge_core::domain::{Colour, DynamicLightKind, HyperFlags, ThingType};

fn thing(kind: DynamicLightKind, colour: Option<Colour>) -> ThingType {
    let mut thing = ThingType::new("A".to_owned(), 1);
    thing.lights[1].kind = kind;
    thing.lights[1].colour = colour;
    thing.lights[1].radius = 100.0;
    thing.convert_old_lights();
    thing
}

#[test]
fn old_lights_become_darker_and_larger() {
    let quadratic = thing(DynamicLightKind::CompatQuadratic, Some(Colour::WHITE));
    let light = &quadratic.lights[1];
    assert_eq!((light.kind, light.radius), (DynamicLightKind::Modulate, 100.0));
    assert_eq!(light.colour, Some(Colour::new(204, 204, 204)));
    assert!(quadratic.hyper_flags.contains(HyperFlags::QUADRATIC_COMPAT));

    let linear = thing(DynamicLightKind::CompatLinear, None);
    assert_eq!(linear.lights[1].radius, 130.0);
    assert_eq!(linear.lights[1].colour, Some(Colour::new(0, 203, 203)));
    assert_eq!(linear.hyper_flags, HyperFlags::NONE);
}

#[test]
fn new_lights_stay() {
    let light = &thing(DynamicLightKind::Add, None).lights[1];
    assert_eq!((light.radius, light.colour), (100.0, None));
}

#[test]
fn a_copy_keeps_its_own_name_and_number() {
    let mut other = ThingType::new("B".to_owned(), 2);
    other.mass = 7.0;
    let mut thing = ThingType::new("A".to_owned(), 1);
    thing.copy_from(&other);
    assert_eq!((thing.name.as_str(), thing.number, thing.mass), ("A", 1, 7.0));
}
