//! Unit tests for `src/random.rs`.

use edge::random::Random;

#[test]
fn sequences_are_independent() {
    let mut mixed = Random::new();
    let mut plain = Random::new();
    for _ in 0..1000 {
        mixed.M_Random();
        assert_eq!(mixed.P_Random(), plain.P_Random());
    }
}

#[test]
fn misc_sequence_repeats_after_256_values() {
    let mut random = Random::new();
    let first: Vec<u8> = (0..256).map(|_| random.M_Random()).collect();
    let second: Vec<u8> = (0..256).map(|_| random.M_Random()).collect();
    assert_eq!(first, second);
}

#[test]
fn misc_state_counts_only_the_misc_sequence() {
    let mut random = Random::new();
    random.P_Random();
    assert_eq!(random.misc_state(), 0);
    for _ in 0..257 {
        random.M_Random();
    }
    assert_eq!(random.misc_state(), 1);
}

#[test]
fn misc_state_can_be_restored() {
    let mut random = Random::new();
    let first = random.M_Random();
    random.M_Random();
    random.set_misc_state(0);
    assert_eq!(random.M_Random(), first);
}

#[test]
fn play_step_changes_when_the_index_wraps() {
    let mut random = Random::new();
    for _ in 0..255 {
        random.P_Random();
    }
    // the state is the index, with the step in the next byte
    assert_eq!(random.P_ReadRandomState() >> 8, 1);
    random.P_Random();
    assert_eq!(random.P_ReadRandomState(), 95 << 8);
}

#[test]
fn certain_outcomes_do_not_consume_a_value() {
    let mut random = Random::new();
    assert!(!random.P_RandomTest(0.0));
    assert!(!random.P_RandomTest(-1.0));
    assert!(random.P_RandomTest(1.0));
    assert!(random.P_RandomTest(2.0));
    assert_eq!(random, Random::new());
}

#[test]
fn saved_state_resumes_the_sequence() {
    let mut random = Random::new();
    for _ in 0..12345 {
        random.P_Random();
    }
    let mut restored = Random::new();
    restored.P_WriteRandomState(random.P_ReadRandomState());
    for _ in 0..1000 {
        assert_eq!(restored.P_Random(), random.P_Random());
    }
}
