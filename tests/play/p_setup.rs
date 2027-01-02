//! Unit tests for `src/play/p_setup.rs`.
//!
//! The gameplay tests check how levels are loaded.

use edge::play::p_setup::crc32_c;

#[test]
fn checksums_of_levels_are_adler32() {
    let empty = crc32_c { crc: 1 };
    assert_eq!(empty.AddBlock(b"").crc, 1);
    assert_eq!(empty.AddBlock(b"Wikipedia").crc, 0x11E6_0398);
    // in one or more parts
    assert_eq!(empty.AddBlock(b"Wiki").AddBlock(b"pedia").crc, 0x11E6_0398);
    // the sums start again before 32 bits are full
    assert_eq!(empty.AddBlock(&[255; 70000]).crc, 0x2A28_6E81);
}
