//! Unit tests for `src/domain/flags.rs`.

use edge_parse::domain::{FlagChange, FlagName, find_choice, find_flag, find_user_flag};

const FLAGS: &[FlagName<i32>] = &[FlagName("FOO", 1, true), FlagName("BAR", 2, false)];

fn describe(change: Option<FlagChange<i32>>) -> Option<(char, i32)> {
    change.map(|change| match change {
        FlagChange::Set(flag) => ('+', flag),
        FlagChange::Clear(flag) => ('-', flag),
        FlagChange::LeaveToUser(flag) => ('?', flag),
    })
}

#[test]
fn a_prefix_can_reverse_a_flag() {
    for (text, expected) in [
        ("FOO", Some(('+', 1))),
        ("enable_foo", Some(('+', 1))),
        ("NO_FOO", Some(('-', 1))),
        ("NOTFOO", Some(('-', 1))),
        ("DISABLE_FOO", Some(('-', 1))),
        // The flag means the opposite of its name.
        ("BAR", Some(('-', 2))),
        ("NO_BAR", Some(('+', 2))),
        ("USER_FOO", None),
        ("OTHER", None),
    ] {
        assert_eq!(describe(find_flag(text, FLAGS)), expected, "{text}");
    }
}

#[test]
fn some_flags_can_be_left_to_the_user() {
    assert_eq!(describe(find_user_flag("USER_FOO", FLAGS)), Some(('?', 1)));
    assert_eq!(describe(find_user_flag("NO_FOO", FLAGS)), Some(('-', 1)));
}

#[test]
fn a_choice_has_no_prefix() {
    let choices = [("LEFT", 1), ("RIGHT_SIDE", 2)];
    assert_eq!(find_choice("rightside", &choices), Some(2));
    assert_eq!(find_choice("NO_LEFT", &choices), None);
}
