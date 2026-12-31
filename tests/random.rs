//! Unit tests for `src/random.rs`.

use edge::random::Random;

#[test]
fn sequences_are_independent() {
    let mut mixed = Random::new();
    let mut plain = Random::new();
    for _ in 0..1000 {
        mixed.misc();
        assert_eq!(mixed.play(), plain.play());
    }
}

#[test]
fn misc_sequence_repeats_after_256_values() {
    let mut random = Random::new();
    let first: Vec<u8> = (0..256).map(|_| random.misc()).collect();
    let second: Vec<u8> = (0..256).map(|_| random.misc()).collect();
    assert_eq!(first, second);
}

#[test]
fn play_step_changes_when_the_index_wraps() {
    let mut random = Random::new();
    for _ in 0..255 {
        random.play();
    }
    // the state is the index, with the step in the next byte
    assert_eq!(random.play_state() >> 8, 1);
    random.play();
    assert_eq!(random.play_state(), 95 << 8);
}

#[test]
fn certain_outcomes_do_not_consume_a_value() {
    let mut random = Random::new();
    assert!(!random.play_test(0.0));
    assert!(!random.play_test(-1.0));
    assert!(random.play_test(1.0));
    assert!(random.play_test(2.0));
    assert_eq!(random, Random::new());
}

#[test]
fn saved_state_resumes_the_sequence() {
    let mut random = Random::new();
    for _ in 0..12345 {
        random.play();
    }
    let mut restored = Random::new();
    restored.set_play_state(random.play_state());
    for _ in 0..1000 {
        assert_eq!(restored.play(), random.play());
    }
}
