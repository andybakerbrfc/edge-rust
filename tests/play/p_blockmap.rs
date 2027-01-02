//! Unit tests for `src/play/p_blockmap.rs`.
//!
//! The gameplay tests check the lists of things and lines.

use edge::play::p_blockmap::P_InterceptVector;
use edge::play::r_defs::divline_t;

#[test]
fn a_trace_reaches_a_line_after_a_part_of_its_length() {
    let trace = divline_t {
        x: 0.0,
        y: 0.0,
        dx: 100.0,
        dy: 0.0,
    };

    let line = divline_t {
        x: 25.0,
        y: -10.0,
        dx: 0.0,
        dy: 20.0,
    };
    assert_eq!(P_InterceptVector(&trace, &line), 0.25);

    let behind = divline_t {
        x: -50.0,
        y: -10.0,
        dx: 0.0,
        dy: 20.0,
    };
    assert_eq!(P_InterceptVector(&trace, &behind), -0.5);

    let parallel = divline_t {
        x: 25.0,
        y: 5.0,
        dx: 10.0,
        dy: 0.0,
    };
    assert_eq!(P_InterceptVector(&trace, &parallel), 0.0);
}
