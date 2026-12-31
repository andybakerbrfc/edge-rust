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

## Names of translated code

The conversion is gradual, so translated code must be easy to compare with the original.

1. **Code moved to Rust without conforming to the new architecture keeps its C/C++ names.** This covers functions and methods (including `static` ones), types, fields, global variables and constants. `P_TryMove` stays `P_TryMove`, not `try_move`, and `mobj_t` stays `mobj_t`.
2. **Turn off the naming warnings for that file only,** with this line below its `//!` comment. Leave out the ones it does not need:

   ```rust
   #![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]
   ```
3. **Overloaded functions** need different names in Rust. Start each with the original name, and name the original in a comment.
4. **When one C++ function becomes several,** the main one keeps the name. The others get Rust names and a comment naming the original, as `find_main_wads` does for `IdentifyVersion`.
5. **Code without a C/C++ original** gets Rust names.
6. **Code gets Rust names when it is moved into the new architecture,** in a separate commit from the translation. Functions that C++ still calls keep their C names.

The architecture is described in [archi-ports.md](archi-ports.md).

## Ports

1. **A port method can be `async`, but does not have to be.** Choose what the method needs.
2. **A port method called during a game tic is synchronous,** and a tic never waits for an `async` one.

The reasons are in [archi-ports.md](archi-ports.md#async-ports).
