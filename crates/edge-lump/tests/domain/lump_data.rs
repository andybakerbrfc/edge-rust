//! Unit tests for `src/domain/lump_data.rs`.

use edge_lump::domain::{LumpData, LumpError};

#[test]
fn it_can_be_used_as_bytes() {
    let data = LumpData::from(&[1, 2, 3][..]);
    assert_eq!(data.len(), 3);
    assert_eq!(data[1..], [2, 3]);
}

#[test]
fn a_clone_is_not_a_copy() {
    let data = LumpData::from(&[1, 2, 3][..]);
    assert_eq!(data.clone().as_ptr(), data.as_ptr());
}

#[test]
fn a_zero_follows_the_contents_and_they_are_aligned() {
    // kept, so that the memory is not used again
    let mut all = Vec::new();
    for len in 0..500 {
        let data = LumpData::from(&vec![7; len][..]);
        assert_eq!(data.as_ptr() as usize % 16, 0);
        // SAFETY: the memory has at least one byte more
        assert_eq!(unsafe { *data.as_ptr().add(len) }, 0);
        all.push(data);
    }
}

#[test]
fn empty_lumps_have_different_addresses() {
    let [a, b] = [LumpData::from(&[][..]), LumpData::from(&[][..])];
    assert_ne!(a.as_ptr(), b.as_ptr());
    assert_eq!(a, b);
}

#[test]
fn a_failed_read_gives_no_data() {
    let failed = LumpData::read_with(3, |_| Err(LumpError::OutsideFile));
    assert!(matches!(failed, Err(LumpError::OutsideFile)));
}
