# Coding standards

Rules for the Rust code in this project.

## Language

1. **New code is in British English:** names, comments, messages and documents, such as `Colourmap` and `initialise`.
2. **Enums with US spelling can stay as they are.**
3. **Names from elsewhere keep their spelling:** [translated code](#names-of-translated-code), [original comments](#original-comments), file formats (`COLORMAP`) and libraries.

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
   A `main.rs` which needs the helpers of rule 5 includes them with `#[path = "../common/mod.rs"] mod common;`.
4. **Test through public functions.** Files in `tests/` cannot use private ones. Test a private function through the public function that calls it, and do not make it public only for a test.
5. **Helpers used by several test files** go in `tests/common/mod.rs`. Use them with `mod common;`.

Tests of the whole game, or against recordings of the C++ version, have a name that describes them, such as `tests/gameplay.rs` and `tests/random_matches_cpp.rs`.

## Names of translated code

The conversion is gradual, so translated code must be easy to compare with the original.

1. **Code moved to Rust without conforming to the new architecture keeps its C/C++ names.** This covers functions and methods (including `static` ones), types, fields, global variables and constants. `P_TryMove` stays `P_TryMove`, not `try_move`, and `mobj_t` stays `mobj_t`. Logging is the exception, see [Logging](#logging).
2. **Turn off the naming warnings for that file only,** with this line below its `//!` comment. Leave out the ones it does not need:

   ```rust
   #![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]
   ```
3. **Overloaded functions** need different names in Rust. Start each with the original name, and name the original in a comment.
4. **When one C++ function becomes several,** the main one keeps the name. The others get Rust names and a comment naming the original, as `find_main_wads` does for `IdentifyVersion`.
5. **Code without a C/C++ original** gets Rust names.
6. **Code gets Rust names when it is moved into the new architecture,** in a separate commit from the translation. Functions that C++ still calls keep their C names.

The architecture is described in [archi-ports.md](archi-ports.md).

## Original comments

Comments from the C/C++ code are part of the project's history and must not be lost.

1. **Comments move to Rust together with the code they describe,** word for word. This also applies to code written for the new architecture.
2. **Signed comments keep their initials and date,** in the format `-XXX- <comment>`:

   ```rust
   // -ACB- 2000/06/08 Quit after we found a file - don't load
   //                  more than one IWAD
   ```
3. **Never change the text of a signed comment,** or sign new text with somebody else's initials. If something needs to be added, write it below, unsigned.
4. **A signed comment stays when its code is no longer needed in Rust.** Put it where the code would have been, and say what happened to that code.
5. **Comments above a function become `///` comments.** Leave out the line with the function's name. Other unsigned comments may be adapted where Rust differs, such as `None` instead of 0.
6. **When only part of a file is translated,** the other comments stay in the C++ file until their code moves too.

## Logging

1. **Rust code logs with the [`log`](https://docs.rs/log) crate:** `error!`, `warn!`, `info!`, `debug!` and `trace!`. Do not use `println!` or `eprintln!`, or add another logging library.
2. **This includes translated code.** `I_Printf`, `I_Warning` and `I_Debugf` become the macros below, as an exception to [Names of translated code](#names-of-translated-code). Leave out the newline at the end.
3. **The backend is specific to EDGE.** It is in `src/logger.rs`, and sends messages to the same places as the C++ code. Only the startup code knows about it.

   | Level | In C++ | Goes to |
   |---|---|---|
   | `error!` | | Console, `edge.log` and `debug.txt`, after `ERROR:` |
   | `warn!` | `I_Warning` | Console, `edge.log` and `debug.txt`, after `WARNING:` |
   | `info!` | `I_Printf` | Console, `edge.log` and `debug.txt` |
   | `debug!`, `trace!` | `I_Debugf` | `debug.txt` |
4. **`error!` does not end the program.** Use `I_Error` or return a `Result` for that.
5. **Log only from the main thread, after the console has started.** The C++ console is not safe to use from other threads, and earlier messages are lost.

## Crates

1. **A crate covers one topic** and is in `crates/`, such as `crates/edge-lump/`. Its unit tests are in its own `tests/` directory.
2. **It has these modules,** each in the namespace of the crate, such as `edge_lump::port`:

   | Module | Contains | Names | Example |
   |---|---|---|---|
   | `port` | Driven ports: what the crate needs from the outside | `Inbound…Port` to read, `Outbound…Port` to write | `InboundArchivePort` |
   | `adapter` | Implementations of the ports | `…Adapter` | `WadArchiveAdapter` |
   | `service` | Driving ports: what other crates use, and their implementations | `…Service`. An implementation has a prefix which says how it works | `LumpService`, `IndexedLumpService` |
   | `domain` | Types used by the other modules | | `LumpName` |

   A crate leaves out the modules it does not need. `edge-parse` and `edge-bsp` have only a `domain`, and `edge-boom` only a `service`, because its caller supplies the data.

   Models of the game, such as typed definitions, are in the `domain` of `edge-core`. It does not depend on other crates of the project, and does not know the file format they come from.
3. **Each main type or trait has its own file,** named after it: `LumpService` is in `src/service/lump_service.rs`.
   - The file contains the type, all its `impl` blocks and its small private helpers. Do not put a type and its `impl` in different files: its private fields would have to be opened to the whole module.
   - Small types which belong together share a file, such as `LumpId`, `LumpInfo` and `LumpKind` in `lump_info.rs`.
   - A type which contains a collection of others has their name with the suffix `Store`, such as `MobjStore` for many `Mobj`. Never only add an `s`: `Mobjs` is too easily read as `Mobj`. This is about types. Fields and variables can be plural, such as `mobjs`.
   - The module file, such as `src/service.rs`, only lists the files and re-exports their public types with `pub use`. The path stays `edge_lump::service::LumpService`.
   - Types for DDF start with `Def`, such as `DefFile` in `edge-ddf`. Types for RTS start with `RadScript`, such as `RadScriptFile` in `edge-rts`. `Ddf` and `Rts` are not used.
4. **Services never use adapters,** only ports. Adapters never use services. `tests/architecture.rs` in each crate checks this.
5. **Other crates use `service` and `domain`.** Only startup code uses `adapter`, to connect everything.
6. **What does not influence the play simulation is not shared with it.** The simulation does not store it, read it or save it, also if C++ does. The crate which uses it owns it. If a savegame needs it, this crate offers it as a state which can be read and written, such as `RendererState` in `edge-renderer`. The simulation may only report that something happens, such as "this object has another skin".

## Ports

1. **A port method can be `async`, but does not have to be.** Choose what the method needs.
2. **A port method called during a game tic is synchronous,** and a tic never waits for an `async` one.

The reasons are in [archi-ports.md](archi-ports.md#async-ports).
