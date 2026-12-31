# Ports and adapters in Rust

How the architecture of the C# project **codecrew** could be used for EDGE in Rust.

This is a study. Nothing here is a rule until it is agreed and moved to [coding-standards.md](coding-standards.md).

**Decided since:** there is one crate for each topic, starting with `edge-lump`, instead of the ten crates for the layers below. The layers are modules in each crate: `port`, `adapter`, `service` and `domain`. See [Crates](coding-standards.md#crates). The rest of this document still describes the ten crates.

The order of the port itself is in [rust-migration.md](rust-migration.md).

## Summary

- **The style fits Rust well.** Each C# project becomes a crate, each port a trait and each message a struct. The compiler enforces most of what codecrew checks with architecture tests.
- **Four things change.** The DI container, the Mediator package and exceptions are replaced by plain Rust. Port methods can be `async` but need not be, see [Async ports](#async-ports).
- **EDGE needs two things codecrew does not:** a crate for the C++ code, and a way for C++ to call back into Rust.
- **Ports go around the simulation, not through it.** One game tic is one command. Monsters, movement and collisions are ordinary functions on a `World`.
- **Code that shares memory with C++ cannot be in the domain yet.** It lives beside the C++ until its raw pointers are gone.
- **Recommendation:** adopt the structure before step 1 of the migration, while there are only twelve Rust source files to move.

The Rust in this document comes from a small prototype which was compiled, linked with C++ in both directions and tested. It is not part of this repository.

## The codecrew style

Everything the program does is a **Command** (changes something) or a **Query** (only reads). A request passes through these layers:

| Layer | Project | Contains |
|---|---|---|
| Driving adapter | `CommandLine` | Turns input into a Command or Query, and shows the result |
| Application | `UseCases` | Commands, Queries and one handler for each |
| Driving ports | `Domain.Ports.Driving` | Interfaces that handlers use, such as `ITodoManager` |
| Driving port implementations | `Infrastructure` | Combine one or more driven ports into something more useful |
| Driven ports | `Domain.Ports.Driven` | Interfaces to the outside: `IInbound…Port` to read, `IOutbound…Port` to write |
| Driven adapters | `Infrastructure.Adapters` | Implement the driven ports with files, SQLite or HTTP |
| Core | `Domain` | Data types and pure rules |
| Boundary | `Contract` | Types published to other systems |
| Composition root | `Composition` | Connects the implementations to the interfaces |

Four rules give the style its character:

1. **A project may only reference the projects listed for it.** `CodeCrew.Architecture.Tests` checks this.
2. **A handler never uses a driven port.** Only `Infrastructure` does.
3. **A handler never sends another Command or Query.** Only a driving adapter does.
4. **External formats stay in the adapters**, as `…Dto` types with `ToDomain()` conversions.

## From C# to Rust

| codecrew | Rust | Notes |
|---|---|---|
| Project | Crate in a workspace | A crate cannot use one missing from its `Cargo.toml`, and cycles are not allowed |
| `internal` | `pub(crate)` | |
| Interface | Trait | |
| `IInboundTodoPort` | `InboundTodoPort` | Rust does not mark traits with an `I` |
| `sealed record` | `struct` with `#[derive(Debug, Clone, PartialEq)]` | |
| Abstract record with subtypes (`CrewWorkEvent`) | `enum` with data | `match` must handle every case |
| `T?` | `Option<T>` | |
| Exceptions | `Result<T, SomeError>` with an error `enum` | The possible errors become part of the port |
| `ValueTask<T>`, `CancellationToken` | Plain `T`, or `async fn` where it helps | See [Async ports](#async-ports) |
| `ChannelReader<T>` | `std::sync::mpsc::Receiver<T>` | Only between threads, such as for sound |
| Constructor injection | `new(port: Rc<dyn SomePort>)` | |
| `AddSingleton` | One `Rc`, cloned for each user | |
| `ServiceCollectionExtensions` in each project | One function in the composition crate | |
| Mediator | A `Handler<R>` trait and `Application::send` | About 30 lines, no package |
| `ToDomain()` extension method | `impl From<Dto> for DomainType` or `TryFrom` | |
| `ILogger<T>` | The `log` crate, with a backend for EDGE | Not a port, as in codecrew. See [coding-standards.md](coding-standards.md#logging) |
| NSubstitute | Small hand-written fakes | See [Tests](#tests) |
| ArchUnitNET | `Cargo.toml`, lints and one test | See [Enforcing the rules](#enforcing-the-rules) |

### What not to copy

- **One type per file.** In Rust a module holds one concept, so a command and its handler share a file. Privacy works by module, and splitting closely related types forces fields to become `pub`.
- **`Contract`.** EDGE publishes no types to other systems.
- **Generics for every port.** `Rc<dyn Port>` is the closest match to C# interfaces and keeps type parameters out of every signature. Use generics only where a measurement shows the need.

### Async ports

**Decided:** a port method *can* be `async`, but does not have to be. In codecrew every driven port method is asynchronous by default. EDGE drops that requirement so that ports fit into the tic cycle. The rule is in [coding-standards.md](coding-standards.md#ports).

Rust has `async` and `await`, and **tokio** is the usual runtime for them. `ValueTask<T>` becomes an `async fn`, `ChannelReader<T>` becomes `tokio::sync::mpsc::Receiver<T>`, and `CancellationToken` exists in `tokio-util`.

**Methods used during a tic are synchronous:**

- **Order matters.** A tic must do the same things in the same order every time, and finish before the next one.
- **C++ is in the middle.** An `extern "C"` function cannot `await`, so each callback from C++ would have to block.

**An `async` method suits work that waits for something outside the program,** such as a network. A tic never waits for it: the work runs on another thread, and the tic collects finished results from a channel.

An `async` port has a cost. A trait with an `async fn` cannot be used as `Rc<dyn Port>`. It needs the `async-trait` crate, methods that return a boxed future, or generics. It is therefore better to keep synchronous and `async` methods in separate ports.

## Crates for EDGE

```mermaid
flowchart TD
    edge["edge<br/>(main program)"] --> composition
    edge --> callbacks["edge-cpp-callbacks"]
    edge --> usecases
    callbacks --> composition["edge-composition"]
    callbacks --> usecases
    composition --> usecases["edge-use-cases"]
    composition --> infrastructure["edge-infrastructure"]
    composition --> adapters["edge-adapters"]
    usecases --> driving["edge-ports-driving"]
    infrastructure --> driving
    infrastructure --> driven["edge-ports-driven"]
    adapters --> driven
    adapters --> engine["edge-engine<br/>(C++ and translated Rust)"]
    driving --> domain["edge-domain"]
    driven --> domain
    engine --> domain
```

An arrow means "may use". Every crate may also use `edge-domain`, except `edge-composition`, which does not need it.

| Crate | codecrew project | In EDGE |
|---|---|---|
| `edge-domain` | `Domain` | Random numbers, definitions, later the `World` and the simulation |
| `edge-ports-driven` | `Domain.Ports.Driven` | Files, lumps, sound, music, frames, input, clock |
| `edge-ports-driving` | `Domain.Ports.Driving` | What handlers may ask for, such as "load the main WADs" |
| `edge-use-cases` | `UseCases` | `LoadMainWadsCommand`, `RunTicCommand`, `SaveGameCommand` |
| `edge-infrastructure` | `Infrastructure` | Implements the driving ports |
| `edge-adapters` | `Infrastructure.Adapters` | Disk, SDL, OpenGL, `rustysynth`, and the C++ engine |
| `edge-composition` | `Composition` | `Application` |
| `edge` | `CommandLine` | `main`, the command line and the main loop |
| `edge-engine` | none | Builds `cpp/`, and holds translated Rust which still shares memory with C++ |
| `edge-cpp-callbacks` | none; it is a second driving adapter | The `extern "C"` functions which C++ calls |

Only the last two and `edge-adapters` may contain `unsafe`.

## Worked example: loading the main WADs

This is a shortened version of `find_main_wads` in `src/game_files.rs`. Today that function reads the disk itself, so its tests need real files.

**Domain.** The error is data. The text shown to the user belongs to the main program.

```rust
/// The WADs which are always loaded first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MainWads {
    pub edge_wad: PathBuf,
    /// Not required: other files can supply the definitions.
    pub definitions_wad: Option<PathBuf>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadWadsError {
    MissingEdgeWad,
}
```

**Driven ports.** One reads and one writes, named as in codecrew:

```rust
/// Driven port for looking at files on the disk.
pub trait InboundGameFilePort {
    fn is_readable(&self, path: &Path) -> bool;
}

/// Driven port for telling the engine which files to load.
pub trait OutboundGameFilePort {
    fn add_edge_wad(&self, path: &Path);
    fn add_definitions_wad(&self, path: &Path);
}
```

**Driving port.**

```rust
/// Driving port for finding the main WADs and handing them to the engine.
pub trait MainWadLoader {
    /// Looks in each directory in turn.
    fn load(&self, directories: &[PathBuf]) -> Result<MainWads, LoadWadsError>;
}
```

**Infrastructure** implements the driving port with the two driven ports:

```rust
pub struct SearchingMainWadLoader {
    disk: Rc<dyn InboundGameFilePort>,
    engine: Rc<dyn OutboundGameFilePort>,
}

impl MainWadLoader for SearchingMainWadLoader {
    fn load(&self, directories: &[PathBuf]) -> Result<MainWads, LoadWadsError> {
        let find = |name: &str| {
            directories
                .iter()
                .map(|directory| directory.join(name))
                .find(|path| self.disk.is_readable(path))
        };
        let wads = MainWads {
            edge_wad: find("edge.wad").ok_or(LoadWadsError::MissingEdgeWad)?,
            definitions_wad: find("edgeds.wad"),
        };

        self.engine.add_edge_wad(&wads.edge_wad);
        if let Some(path) = &wads.definitions_wad {
            self.engine.add_definitions_wad(path);
        }
        Ok(wads)
    }
}
```

**Use case.** The two traits at the top are written once, and replace the Mediator's interfaces:

```rust
/// A Command or Query.
pub trait Request {
    type Response;
}

/// Carries out one kind of Command or Query.
pub trait Handler<R: Request> {
    fn handle(&self, request: R) -> R::Response;
}

/// Command to find the main WADs and hand them to the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadMainWadsCommand {
    pub directories: Vec<PathBuf>,
}

impl Request for LoadMainWadsCommand {
    type Response = Result<MainWads, LoadWadsError>;
}

pub struct LoadMainWadsCommandHandler {
    loader: Rc<dyn MainWadLoader>,
}

impl Handler<LoadMainWadsCommand> for LoadMainWadsCommandHandler {
    fn handle(&self, command: LoadMainWadsCommand) -> Result<MainWads, LoadWadsError> {
        self.loader.load(&command.directories)
    }
}
```

**Adapter.** The C++ engine is an external system like any other. Its number for a kind of file is part of its format, so it stays here:

```rust
/// Same values as `filekind_e` in cpp/src/w_wad.h.
#[repr(i32)]
enum FileKindDto {
    EWad = 2,
    DWad = 3,
}

/// The part of the engine which is still C++.
pub struct CppEngineAdapter;

impl CppEngineAdapter {
    fn add(&self, path: &Path, kind: FileKindDto) {
        let name = CString::new(path.as_os_str().as_bytes()).expect("a path has no NUL");
        // SAFETY: `name` is a valid C string, and the engine copies it.
        unsafe { edge_engine::W_Add(name.as_ptr(), kind as c_int) }
    }
}

impl OutboundGameFilePort for CppEngineAdapter {
    fn add_edge_wad(&self, path: &Path) {
        self.add(path, FileKindDto::EWad);
    }
    fn add_definitions_wad(&self, path: &Path) {
        self.add(path, FileKindDto::DWad);
    }
}
```

When WAD loading moves to Rust, only this adapter is replaced.

**Main program.**

```rust
match application.send(LoadMainWadsCommand { directories }) {
    Ok(wads) => println!("loaded {wads:?}"),
    Err(LoadWadsError::MissingEdgeWad) => {
        eprintln!("Could not find required edge.wad!");
        std::process::exit(1);
    }
}
```

## Composition without a container

The composition crate creates every object once. A missing dependency is a compile error, where a container fails at run time. Shortened here to two requests:

```rust
/// The assembled program. Plays the part of the Mediator.
pub struct Application {
    load_main_wads: LoadMainWadsCommandHandler,
    run_tic: RunTicCommandHandler,
}

impl Application {
    pub fn new() -> Self {
        // one adapter behind two ports
        let engine = Rc::new(CppEngineAdapter);
        let loader = SearchingMainWadLoader::new(Rc::new(DiskAdapter), engine.clone());
        Self {
            load_main_wads: LoadMainWadsCommandHandler::new(Rc::new(loader)),
            run_tic: RunTicCommandHandler::new(Rc::new(EngineTicRunner(engine))),
        }
    }

    /// Runs a Command or Query. One without a handler does not compile.
    pub fn send<R: Request>(&self, request: R) -> R::Response
    where
        Self: Handler<R>,
    {
        self.handle(request)
    }
}

handlers! {
    LoadMainWadsCommand => load_main_wads,
    RunTicCommand => run_tic,
}
```

`handlers!` is a ten-line macro that passes each request to its field.

This is also where the operating system is chosen. Music is the clearest case: one `OutboundMusicPort`, a `rustysynth` adapter for all systems, and one for the native Windows player selected with `cfg(target_os = "windows")`.

## C++ on both sides

```mermaid
flowchart LR
    main["edge"] -->|RunTicCommand| app["Application"]
    app --> adapter["CppEngineAdapter"]
    adapter --> cpp["C++ engine"]
    cpp -->|"P_Random()"| callbacks["edge-cpp-callbacks"]
    callbacks -->|TakePlayRandomCommand| app
```

- **Rust calls C++** through a driven adapter. This replaces `src/bridge.rs`.
- **C++ calls Rust** through a driving adapter. Each `extern "C"` function sends a Command or Query, like the command line does.

C++ cannot carry a reference to `Application`, so one global is unavoidable. It stays private to this crate:

```rust
thread_local! {
    static APPLICATION: OnceCell<Rc<Application>> = const { OnceCell::new() };
}

#[unsafe(no_mangle)]
pub extern "C" fn P_Random() -> c_int {
    application(|app| app.send(TakePlayRandomCommand)).into()
}
```

Two dangers:

- **Re-entry.** C++ calls back while a Rust call is still running. Ports take `&self` and keep changing state in a `RefCell`, so an adapter must not hold a borrow while it calls C++, or the callback panics. This is the existing rule "never hold a lock while calling C++".
- **Threads.** `thread_local!` means that only the main thread can use `Application`. The SDL audio callback runs on another thread, so it must get its data through a channel or a buffer owned by the sound adapter.

**Cost.** In the prototype, a call to `P_Random` through all the layers took 4.9 ns, against 12.5 ns with a global `Mutex` like the one in `src/random.rs`. The layers are not a problem, even for a function called this often.

## Where the simulation goes

codecrew mostly waits for a language model. EDGE runs 35 tics a second over thousands of objects that all refer to each other. So the style applies at the edge of the simulation, not inside it.

| | Ports? | Why |
|---|---|---|
| Files, sound, music, video, input, clock | Yes | They are outside the program, and vary by system |
| Running one tic | One command | The simulation is a rule of the domain |
| Movement, collisions, monsters, doors | No | Pure rules on a `World`, called as normal functions |
| Random numbers | No, a field of `World` | They are game state, stored in savegames |
| Drawing a frame | One port, given `&World` | Copying the world into a DTO for each frame is waste |

**Effects are returned, not called.** The simulation starts sounds from about ten files. With a sound port, the domain would depend on a port, which the style forbids. Instead a tic returns what happened:

```rust
pub enum GameEvent {
    SoundStarted { sound: SoundId, source: SoundSource },
    MessageShown { player: PlayerId, text: MessageId },
    LevelFinished { exit: Exit },
}

impl World {
    pub fn run_tic(&mut self, commands: &[TicCommand]) -> Vec<GameEvent> { /* … */ }
}
```

The driving port implementation then passes the events to the sound and message ports. This is the idea of `CrewWorkEvent` in codecrew. It also lets a test check sounds without a sound device. This part is a design sketch and was not in the prototype.

**This is the final state, not the first translation.** Until the last C++ user of `mobj_t` is ported, translated code needs raw pointers, calls C++ in the middle of a tic, and must keep the old order of operations. It belongs in `edge-engine`, and [keeps its C/C++ names](coding-standards.md#names-of-translated-code). It moves to `edge-domain`, and gets Rust names, when its pointers have become index types (step 12).

## Enforcing the rules

| Rule in codecrew | In Rust |
|---|---|
| Allowed project references | The compiler: the crate is not in `Cargo.toml`. A test guards against adding it |
| Handlers do not use driven ports | The compiler: `edge-use-cases` does not depend on `edge-ports-driven` |
| Handlers do not use the Mediator | The compiler: `Application` is in a crate that already depends on `edge-use-cases`, so it would be a cycle |
| Every message has a handler | The compiler, as soon as it is sent |
| No I/O in the core | A test that searches the source for `std::fs`, `std::env` and similar |
| Messages do not mention ports | Review only |
| The main program does not call handlers directly | Review only |
| *(new)* No `unsafe` outside the three crates | `unsafe_code = "forbid"` in each `Cargo.toml` |

The test holds the same table as codecrew's `LayerReferenceTests`, and compares it with `cargo metadata`:

```rust
/// Which of the project's own crates each crate may use.
const ALLOWED: &[(&str, &[&str])] = &[
    ("edge-domain", &[]),
    ("edge-ports-driven", &["edge-domain"]),
    ("edge-ports-driving", &["edge-domain"]),
    ("edge-use-cases", &["edge-domain", "edge-ports-driving"]),
    ("edge-infrastructure", &["edge-domain", "edge-ports-driven", "edge-ports-driving"]),
    ("edge-engine", &["edge-domain"]),
    ("edge-adapters", &["edge-domain", "edge-engine", "edge-ports-driven"]),
    ("edge-composition", &["edge-adapters", "edge-infrastructure", "edge-use-cases"]),
    ("edge-cpp-callbacks", &["edge-composition", "edge-domain", "edge-use-cases"]),
    ("edge", &["edge-composition", "edge-cpp-callbacks", "edge-domain", "edge-use-cases"]),
];
```

It needs `serde_json` as a development dependency. In the prototype, a forbidden dependency failed the test. A forbidden `use`, a message without a handler and an `unsafe` block each failed to compile.

## Tests

The current [coding standards](coding-standards.md) work unchanged inside each crate: `crates/edge-infrastructure/src/main_wad_loader.rs` is tested by `crates/edge-infrastructure/tests/main_wad_loader.rs`.

A fake is a few lines, because the ports are small:

```rust
struct FakeDisk(&'static [&'static str]);

impl InboundGameFilePort for FakeDisk {
    fn is_readable(&self, path: &Path) -> bool {
        self.0.iter().any(|file| Path::new(file) == path)
    }
}

#[test]
fn definitions_are_loaded_after_edge_wad() {
    let engine = Rc::new(FakeEngine::default());
    let disk = Rc::new(FakeDisk(&["game/edge.wad", "iwads/edgeds.wad"]));
    let loader = SearchingMainWadLoader::new(disk, engine.clone());

    loader.load(&["iwads".into(), "game".into()]).unwrap();

    let expected = [PathBuf::from("game/edge.wad"), "iwads/edgeds.wad".into()];
    assert_eq!(*engine.0.borrow(), expected);
}
```

codecrew prefers NSubstitute to hand-written fakes. The Rust equivalent is the `mockall` crate. It is not needed for ports of this size.

The gameplay tests stay as they are. They run the whole program and are the real check on the simulation.

## Where the current files go

| Now | Goes to |
|---|---|
| `src/main.rs` | `edge` |
| `src/engine.rs` | Main loop to `edge`; startup steps to `edge-use-cases` and `edge-infrastructure`; `StateRecorder` to `edge-adapters` |
| `src/args.rs` | `Args` to `edge-domain`, reading response files to `edge-adapters`, its C functions to `edge-cpp-callbacks` |
| `src/settings.rs` | Settings to `edge-domain`. The `#[repr(C)]` layouts to `edge-adapters` as DTOs |
| `src/game_files.rs`, `src/directories.rs` | Search rules to `edge-infrastructure`, disk access to `edge-adapters` |
| `src/random.rs` | `Random` to `edge-domain`, its C functions to `edge-cpp-callbacks` |
| `src/path.rs` | `edge-domain` |
| `src/logger.rs` | `edge-adapters`, installed by `edge` |
| `src/c_text.rs` | Split between the crates that need it |
| `src/bridge.rs`, `build.rs` | `edge-engine`, with safe wrappers in `edge-adapters` |

For the later steps of the migration:

| Component | Goes to |
|---|---|
| glBSP | `edge-domain`: node building is a pure algorithm |
| WAD, DDF and RTS readers | `edge-adapters`: each is an external format, converted to domain types |
| COAL | `edge-adapters`, behind a script port |
| Simulation | `edge-engine` first, then `edge-domain` |
| Savegames | `edge-adapters`, with DTOs for the file format |
| Sound, music, renderer, SDL | `edge-adapters`, one module for each |

## Costs

- **More pieces for each feature.** Loading the main WADs needs a message, a handler, three traits, one implementation and two adapters.
- **Some layers do nothing.** In codecrew, six of the seven `…Store` classes only pass three calls to their ports. EDGE would have the same with `RunTicCommand`. The benefit is that rule 2 has no exceptions, so the compiler can enforce it.
- **Harder to compare with C++.** The migration plan says "translate first, improve later". Splitting a file into layers while translating it breaks that. Translate into `edge-engine` first, and move code to its layer in a separate commit.
- **The structure can hide gameplay changes.** Returning events instead of calling functions changes when things happen. Each such change needs the gameplay tests.

## Introducing it

1. **Create the workspace** with the ten crates and the architecture test. Move `bridge.rs`, `build.rs` and `random.rs`. The gameplay tests must give the same results.
2. **Move startup** as in the worked example, one command at a time.
3. **Write new code in its layer.** glBSP (step 1 of the migration) has no shared memory with the game, so it can go straight to its final crate.
4. **Translate the simulation into `edge-engine`,** file by file, as already planned.
5. **Move it to `edge-domain`** once its pointers are gone.

The migration plan names directories such as `src/wad/` and `src/play/`. They would become modules in these crates.

## Decisions needed

| | Question | Recommendation |
|---|---|---|
| 1 | Adopt this structure? | Yes, before step 1 of the migration |
| 2 | Ten crates, or modules in one crate? | **Decided:** one crate for each topic, with the layers as modules. A test in each crate enforces the rules |
| 3 | Keep the driving port layer when it only passes calls on? | Yes, as in codecrew. An exception would give handlers access to the driven ports |
| 4 | Names without the `I` prefix? | **Decided:** yes. `Inbound` and `Outbound` stay, and driving ports are called services |
| 5 | Hand-written fakes instead of a mocking library? | Yes |

If agreed, the rules go into `docs/coding-standards.md`, so that agents follow them, and the paths in the migration plan are updated.
