//! Unit tests for `src/domain/build_time.rs`.

use edge_bsp_gen::domain::BuildTime;

#[test]
fn is_written_as_in_the_c_version() {
    let time = BuildTime { year: 2027, month: 1, day: 2, hour: 3, minute: 4, second: 5 };
    assert_eq!(time.to_string(), "2027-01-02 03:04:05.0000");
}
