//! Checks which modules use each other.  The compiler does not check this
//! inside a crate.

use std::path::{Path, PathBuf};

/// `src/<module>.rs` and everything in `src/<module>/`.
fn files_of(module: &str) -> Vec<PathBuf> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join(format!("{module}.rs"))];
    let mut directories = vec![src.join(module)];
    while let Some(directory) = directories.pop() {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() { directories.push(path) } else { files.push(path) }
        }
    }
    files
}

fn assert_uses_only(module: &str, allowed: &[&str]) {
    for path in files_of(module) {
        let source = std::fs::read_to_string(&path).unwrap();
        // would hide the module names from the check below
        assert!(
            !source.contains("use crate::{"),
            "{}: write one `use` for each module",
            path.display()
        );
        for other in ["adapter", "domain", "port", "service"] {
            if other == module || allowed.contains(&other) {
                continue;
            }
            let forbidden = [format!("crate::{other}"), format!("super::{other}")];
            for (i, line) in source.lines().enumerate() {
                let code = line.split("//").next().unwrap();
                assert!(
                    !forbidden.iter().any(|f| code.contains(f)),
                    "{}:{} must not use `{other}`",
                    path.display(),
                    i + 1
                );
            }
        }
    }
}

#[test]
fn the_domain_uses_nothing() {
    assert_uses_only("domain", &[]);
}

#[test]
fn ports_use_only_the_domain() {
    assert_uses_only("port", &["domain"]);
}

#[test]
fn services_do_not_use_adapters() {
    assert_uses_only("service", &["domain", "port"]);
}

#[test]
fn adapters_do_not_use_services() {
    assert_uses_only("adapter", &["domain", "port"]);
}
