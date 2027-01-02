//! Unit tests for `src/play/p_lights.rs`.

use std::ffi::c_int;

use crate::world::{line, sector};
use edge::play::ddf::line::{
    LITE_Fade, LITE_FireFlicker, LITE_Flash, LITE_Glow, LITE_None, LITE_Set, LITE_Strobe,
    lightdef_c,
};
use edge::play::p_lights::{
    EV_Lights, P_DestroyAllLights, P_NewLight, P_RunLights, light_at, light_count,
};
use edge::play::r_defs::sector_t;

const DEFINITION: lightdef_c = lightdef_c {
    r#type: LITE_None,
    level: 64,
    chance: 0.0,
    darktime: 1,
    brighttime: 2,
    sync: 0,
    step: 10,
};

/// The light of the sector in each tic.  This is a pointer, because a reference
/// would promise that nothing else changes the sector.
fn run(sec: *mut sector_t, tics: usize) -> Vec<c_int> {
    (0..tics)
        .map(|_| {
            // SAFETY: the tests keep the sector and the definition
            unsafe {
                P_RunLights();
                (*sec).props.lightlevel
            }
        })
        .collect()
}

/// The light of a sector in each tic, which starts at 100 next to one with 80.
fn effect(definition: lightdef_c, tics: usize) -> Vec<c_int> {
    let (mut sec, mut other, mut ld) = (sector(), sector(), line());
    sec.props.lightlevel = 100;
    other.props.lightlevel = 80;
    ld.flags = 4; // MLF_TwoSided
    (ld.frontsector, ld.backsector) = (&mut *sec, &mut *other);
    let mut lines = [&mut *ld as *mut _];
    (sec.linecount, sec.lines) = (1, lines.as_mut_ptr());

    let sec: *mut sector_t = &mut *sec;

    // SAFETY: everything exists until the lights are destroyed
    assert!(unsafe { EV_Lights(sec, &definition) });
    let levels = run(sec, tics);
    P_DestroyAllLights();
    levels
}

#[test]
fn set_changes_the_light_once() {
    let levels = effect(
        lightdef_c {
            r#type: LITE_Set,
            ..DEFINITION
        },
        4,
    );
    assert_eq!(levels, [100, 64, 64, 64]);
}

#[test]
fn fade_goes_to_the_new_light_in_steps() {
    let definition = lightdef_c {
        r#type: LITE_Fade,
        level: 75,
        brighttime: 1,
        ..DEFINITION
    };
    assert_eq!(effect(definition, 5), [90, 80, 75, 75, 75]);
}

#[test]
fn strobe_changes_between_the_light_and_the_darkest_neighbour() {
    let levels = effect(
        lightdef_c {
            r#type: LITE_Strobe,
            ..DEFINITION
        },
        7,
    );
    assert_eq!(levels, [80, 100, 100, 80, 100, 100, 80]);
}

#[test]
fn glow_goes_down_and_up_in_steps() {
    let levels = effect(
        lightdef_c {
            r#type: LITE_Glow,
            ..DEFINITION
        },
        8,
    );
    assert_eq!(levels, [90, 80, 80, 90, 90, 100, 90, 80]);
}

#[test]
fn flash_depends_on_its_chance() {
    let definition = lightdef_c {
        r#type: LITE_Flash,
        chance: 1.0,
        ..DEFINITION
    };
    assert_eq!(effect(definition, 3), [80, 80, 80]);
    assert_eq!(
        effect(
            lightdef_c {
                chance: 0.0,
                ..definition
            },
            3
        ),
        [100, 100, 100]
    );
}

#[test]
fn a_fire_flickers_between_both() {
    let levels = effect(
        lightdef_c {
            r#type: LITE_FireFlicker,
            step: 3,
            ..DEFINITION
        },
        200,
    );
    assert!(levels.iter().all(|level| (80..=100).contains(level)));
    assert!(levels.iter().any(|&level| level != levels[0]));
}

#[test]
fn a_light_without_effect_does_nothing() {
    assert_eq!(effect(DEFINITION, 3), [100, 100, 100]);
}

#[test]
fn a_finished_light_is_used_again() {
    let (mut first, mut second) = (sector(), sector());
    let definition = lightdef_c {
        r#type: LITE_Set,
        brighttime: 1,
        ..DEFINITION
    };
    // SAFETY: everything exists until the lights are destroyed
    unsafe {
        EV_Lights(&mut *first, &definition);
        EV_Lights(&mut *first, &definition);
        assert_eq!(light_count(), 1);
        EV_Lights(&mut *second, &definition);
        assert_eq!(light_count(), 2);

        P_RunLights();
        EV_Lights(&mut *second, &definition);
        assert_eq!(light_count(), 2);
        assert!(std::ptr::eq((*light_at(0)).sector, &*second));
    }
    P_DestroyAllLights();
    assert_eq!(light_count(), 0);
}

#[test]
fn savegames_find_lights_by_their_index() {
    let light = P_NewLight();
    assert!(std::ptr::eq(light_at(0), light));
    assert!(light_at(1).is_null());
    assert!(light_at(-1).is_null());
    P_DestroyAllLights();
    assert!(light_at(0).is_null());
}
