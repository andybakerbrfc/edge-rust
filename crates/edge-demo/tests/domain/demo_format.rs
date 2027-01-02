//! Unit tests for `src/domain/demo_format.rs`.

use edge_demo::adapter::{BinaryDemoAdapter, TextDemoAdapter};
use edge_demo::domain::DemoFormat;

use crate::common;

#[test]
fn names() {
    assert_eq!("text".parse(), Ok(DemoFormat::Text));
    assert_eq!("Binary".parse(), Ok(DemoFormat::Binary));
    assert!("lmp".parse::<DemoFormat>().unwrap_err().contains("'lmp'"));
}

#[test]
fn files_are_recognised() {
    let (mut text, mut binary) = (Vec::new(), Vec::new());
    common::write(&mut TextDemoAdapter::new(&mut text), &common::demo(true));
    common::write(&mut BinaryDemoAdapter::new(&mut binary), &common::demo(true));
    assert_eq!(DemoFormat::of_file(&text), DemoFormat::Text);
    assert_eq!(DemoFormat::of_file(&binary), DemoFormat::Binary);
}
