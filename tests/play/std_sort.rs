//! Unit tests for `src/play/std_sort.rs`.

use edge::play::std_sort::std_sort;

/// The order of elements with the same key is different in other ways to sort, and
/// influences the game.  The expected numbers are from the same program in C++,
/// with `std::sort` of libstdc++.
#[test]
fn elements_with_the_same_key_are_in_the_order_of_cpp() {
    let mut state: u32 = 1;
    let mut random = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        state >> 16
    };

    for (range, expected) in [
        (3, 0x4d977b44da52c0cf),
        (20, 0x12672a218121bdf5),
        (60000, 0xfce56e60cddfeb22),
    ] {
        let mut hash: u64 = 14695981039346656037;

        for round in 0..2000 {
            let n = if round < 1900 {
                random() % 120
            } else {
                random() % 4000
            };
            let mode = random() % 4;
            let mut list: Vec<(u32, u32)> = (0..n)
                .map(|i| match mode {
                    0 => (i / 2, i),
                    1 => (n - i, i),
                    2 => (i * 7 % 5, i),
                    _ => (random() % range, i),
                })
                .collect();

            std_sort(&mut list, |a, b| a.0 < b.0);

            for (_, i) in list {
                hash = (hash ^ u64::from(i)).wrapping_mul(1099511628211);
            }
        }
        assert_eq!(hash, expected, "keys below {range}");
    }
}
