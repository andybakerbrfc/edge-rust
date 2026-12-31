# Coding standards

Rules for the Rust code in this project.

## Unit tests

1. **Unit tests go in `tests/`, never in `src/`.** A source file contains no `#[cfg(test)]` module and no `#[test]` function.
2. **A test file has the name of the source file it tests.** The tests for `src/args.rs` are in `tests/args.rs`, and start with this line:

   ```rust
   //! Unit tests for `src/args.rs`.
   ```
3. **Source files in a subdirectory** are tested in a directory of the same name. Cargo does not find test files in subdirectories by itself, so the directory needs a `main.rs` which lists them:

   ```text
   src/play/map.rs     tests/play/main.rs    contains "mod map;"
                       tests/play/map.rs     the tests
   ```
4. **Test through public functions.** Files in `tests/` cannot use private ones. Test a private function through the public function that calls it, and do not make it public only for a test.
5. **Helpers used by several test files** go in `tests/common/mod.rs`. Use them with `mod common;`.

Tests of the whole game, or against recordings of the C++ version, have a name that describes them, such as `tests/gameplay.rs` and `tests/random_matches_cpp.rs`.
