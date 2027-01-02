//! Unit tests for `src/repeat_limit.rs`.

use edge::repeat_limit::{Repeat, RepeatLimit};

#[test]
fn three_warnings_are_shown() {
    let limit = RepeatLimit::new();
    let results: Vec<Repeat> = (0..6).map(|_| limit.next()).collect();
    use Repeat::{Hide, Show, Summarise};
    assert_eq!(results, [Show, Show, Show, Summarise, Hide, Hide]);
}
