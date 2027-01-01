//! Unit tests for `src/domain/flag_set.rs`.

use edge_core::domain::ThingFlags;

const BOTH: ThingFlags = ThingFlags::SOLID.and(ThingFlags::SPECIAL);

#[test]
fn several_flags_can_be_set_and_cleared() {
    let mut flags = ThingFlags::NONE;
    flags.set(BOTH, true);
    assert_eq!(flags, BOTH);
    flags.set(ThingFlags::SPECIAL, false);
    assert_eq!(flags, ThingFlags::SOLID);
}

#[test]
fn contains_needs_all_flags_and_intersects_only_one() {
    assert!(BOTH.contains(ThingFlags::SOLID) && !ThingFlags::SOLID.contains(BOTH));
    assert!(ThingFlags::SOLID.intersects(BOTH) && !BOTH.intersects(ThingFlags::FUZZY));
}

#[test]
fn flags_have_the_same_bits_as_in_cpp() {
    assert_eq!(ThingFlags::SPECIAL.bits(), 1);
    assert_eq!(ThingFlags::TOUCHY.bits(), 1 << 28);
}
