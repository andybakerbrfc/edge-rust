//! Unit tests for `src/play/p_switch.rs`.
//!
//! The switches belong to C++, so that the gameplay tests and screenshots check
//! `P_ChangeSwitchTexture`.

use std::ptr;

use crate::world::{line, side};
use edge::play::constants::{BWH_Bottom, BWH_Middle, BWH_Top};
use edge::play::opaque::image_c;
use edge::play::p_switch::{
    P_ButtonIsPressed, P_ClearButtons, P_UpdateButtons, button_at, button_count, new_button,
};

#[test]
fn a_button_gets_its_image_back_after_its_time() {
    for part in [BWH_Top, BWH_Middle, BWH_Bottom] {
        let (mut ld, mut front) = (line(), side());
        ld.side[0] = &mut *front;
        // only compared, never read
        let image = ptr::without_provenance::<image_c>(8);

        // SAFETY: the line exists until the buttons are deleted
        unsafe {
            let button = new_button();
            ((*button).line, (*button).r#where) = (&mut *ld, part);
            ((*button).bimage, (*button).btimer) = (image, 2);

            P_UpdateButtons();
            assert!(P_ButtonIsPressed(&*ld));
            assert!(front.top.image.is_null());

            P_UpdateButtons();
            assert!(!P_ButtonIsPressed(&*ld));
            // it stays in the list, for the next switch
            assert_eq!(button_count(), 1);
            assert!((*button).line.is_null());
            P_UpdateButtons();
        }
        let images = [front.top.image, front.middle.image, front.bottom.image];
        for (i, found) in images.into_iter().enumerate() {
            assert_eq!(ptr::eq(found, image), i as i32 + 1 == part);
        }
        P_ClearButtons();
        assert_eq!(button_count(), 0);
    }
}

#[test]
fn only_the_line_of_a_button_is_pressed() {
    let (mut pressed, other) = (line(), line());
    // SAFETY: the new button is in the list
    unsafe {
        let button = new_button();
        ((*button).line, (*button).btimer) = (&mut *pressed, 35);
    }
    assert!(P_ButtonIsPressed(&*pressed));
    assert!(!P_ButtonIsPressed(&*other));
    P_ClearButtons();
    assert!(!P_ButtonIsPressed(&*pressed));
}

#[test]
fn savegames_find_buttons_by_their_index() {
    let button = new_button();
    assert!(ptr::eq(button_at(0), button));
    assert!(button_at(1).is_null());
    assert!(button_at(-1).is_null());
    P_ClearButtons();
}
