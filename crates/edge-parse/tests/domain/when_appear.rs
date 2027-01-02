//! Unit tests for `src/domain/when_appear.rs`.

use edge_core::domain::WhenAppear;
use edge_parse::domain::read_when_appear;

fn bits(text: &str) -> Option<u32> {
    read_when_appear(text).map(WhenAppear::bits)
}

#[test]
fn skills_and_modes_are_combined() {
    assert_eq!(bits("1:2:SP"), Some(0x0103));
    assert_eq!(bits("2-4:coop"), Some(0x020e));
}

#[test]
fn what_is_not_mentioned_is_not_restricted() {
    assert_eq!(bits("3"), Some(0x0704));
    assert_eq!(bits("DM"), Some(0x041f));
}

#[test]
fn an_exclamation_mark_means_the_opposite() {
    assert_eq!(bits("!4-5"), Some(0x0707));
}

#[test]
fn bad_ranges_are_errors() {
    for wrong in ["1-6", "4-2", "-3", "3-"] {
        assert_eq!(bits(wrong), None, "{wrong}");
    }
}
