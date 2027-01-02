//! Unit tests for `src/adapter/system_clock_adapter.rs`.

use edge_bsp_gen::adapter::SystemClockAdapter;
use edge_bsp_gen::port::InboundClockPort;

#[test]
#[cfg(unix)]
fn gives_a_possible_time() {
    let time = SystemClockAdapter.now().unwrap();
    assert!(time.year >= 2026);
    assert!((1..=12).contains(&time.month));
    assert!((1..=31).contains(&time.day));
    assert!((0..24).contains(&time.hour));
    assert!((0..60).contains(&time.minute));
    assert!((0..=60).contains(&time.second));
}
