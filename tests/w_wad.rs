//! Unit tests for `src/w_wad.rs`.

use edge::w_wad::{LumpsInUse, lump_name};
use edge_lump::domain::LumpData;

#[test]
fn a_lump_is_kept_until_its_last_user_is_done() {
    let mut lumps = LumpsInUse::default();
    let data = LumpData::from(&b"text"[..]);
    let first = lumps.add_user(data.clone());
    let second = lumps.add_user(data.clone());
    // the same memory, not a copy
    assert_eq!([first, second], [data.as_ptr(); 2]);
    assert_eq!(lumps.get(first), Some((&data, 2)));

    assert!(lumps.remove_user(first));
    assert_eq!(lumps.get(second), Some((&data, 1)));
    assert!(lumps.remove_user(second));
    assert_eq!(lumps.get(second), None);
}

#[test]
fn an_unknown_address_is_noticed() {
    let mut lumps = LumpsInUse::default();
    assert!(!lumps.remove_user(std::ptr::null()));
    let address = lumps.add_user(LumpData::from(&b"a"[..]));
    assert!(!lumps.remove_user(address.wrapping_add(1)));
    assert!(lumps.remove_user(address));
    assert!(!lumps.remove_user(address));
}

#[test]
fn a_name_with_nine_letters_loses_the_last_one() {
    let name = |text: &str| lump_name(text.as_bytes()).map(|name| name.to_string());
    assert_eq!(name("playpal").as_deref(), Some("PLAYPAL"));
    assert_eq!(name("LONGNAME").as_deref(), Some("LONGNAME"));
    assert_eq!(name("LONGNAMES").as_deref(), Some("LONGNAME"));
    assert_eq!(name("LONGNAMES2"), None);
}
