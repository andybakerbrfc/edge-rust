//! Unit tests for `src/domain/rad_script_action.rs`.

use edge_core::domain::ScriptHeight;

#[test]
fn two_heights_are_special() {
    assert_eq!(ScriptHeight::from(-2147483648.0), ScriptHeight::Floor);
    assert_eq!(ScriptHeight::from(2147483648.0), ScriptHeight::Ceiling);
    assert_eq!(ScriptHeight::from(-32000.0), ScriptHeight::At(-32000.0));
}
