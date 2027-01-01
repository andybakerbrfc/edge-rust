//! Helpers used by several test files.
#![allow(dead_code)]

use std::cell::RefCell;
use std::fmt::Write;
use std::sync::Once;

use edge_coal::service::{BytecodeScriptService, NativeCall, ScriptService};
use log::{LevelFilter, Log, Metadata, Record};

thread_local! {
    /// What the script of this test did: log messages and calls of native functions.
    static JOURNAL: RefCell<String> = const { RefCell::new(String::new()) };
}

struct JournalLogger;

impl Log for JournalLogger {
    fn enabled(&self, _: &Metadata) -> bool {
        true
    }

    fn log(&self, record: &Record) {
        write_line(&record.args().to_string());
    }

    fn flush(&self) {}
}

pub fn write_line(line: &str) {
    JOURNAL.with_borrow_mut(|journal| writeln!(journal, "{line}").unwrap());
}

/// Returns what was written since the last call.
pub fn take_journal() -> String {
    JOURNAL.take()
}

/// A service with the functions in `data/natives.txt`.  Each line has the name, the type of
/// the result (`-` is none) and the types of the parameters.  The functions write their
/// parameters to the journal, and return numbers which only depend on the number of calls.
/// The program that wrote the expected files with the C++ version had the same functions.
pub fn service() -> BytecodeScriptService {
    static LOGGER: Once = Once::new();
    LOGGER.call_once(|| {
        log::set_logger(&JournalLogger).unwrap();
        log::set_max_level(LevelFilter::Info);
    });
    take_journal();

    let counter = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut service = BytecodeScriptService::default();
    for line in include_str!("../data/natives.txt").lines() {
        let fields: Vec<&'static str> = line.split(' ').collect();
        let [name, result, parameters] = fields[..] else { panic!("wrong line: {line}") };
        let counter = counter.clone();
        let function = move |call: &mut NativeCall| {
            write_line(&format!("{name} {}{}", call.argument_count(), texts(call, parameters)));
            if name == "badparm" {
                call.number(3)?;
            }

            counter.set(counter.get() + 1);
            let calls = counter.get();
            let value = match name {
                "math.random" => f64::from(calls % 97) / 97.0,
                "player.num_players" => 1.0,
                _ => f64::from(calls * 37 % 101) / 4.0,
            };
            match result {
                "f" => call.return_number(value),
                "v" => call.return_vector([value, value + 1.0, value * 2.0]),
                "s" if calls % 5 == 0 => call.return_text(b""),
                "s" if calls % 3 == 0 => call.return_text(b"str"),
                "s" => call.return_text(format!("str{}", calls % 5).as_bytes()),
                _ => {}
            }
            Ok(())
        };
        service.add_native_function(name, Box::new(function));
    }
    service
}

/// Strings in quotes, and the bits of numbers.
fn texts(call: &NativeCall, parameters: &str) -> String {
    let bits = |value: f64| format!(" {:x}", value.to_bits());
    let text = |(p, kind): (usize, char)| match kind {
        's' => format!(" \"{}\"", call.text(p).unwrap().to_str().unwrap()),
        'v' => call.vector(p).unwrap().map(bits).concat(),
        'f' => bits(call.number(p).unwrap()),
        _ => String::new(),
    };
    parameters.chars().enumerate().map(text).collect()
}

/// Compiles a script.
pub fn compile(service: &mut BytecodeScriptService, script: &str) {
    let result = service.compile(script.as_bytes(), "script");
    write_line(if result.is_ok() { "compiled" } else { "errors" });
}

/// Runs a function.
pub fn run(service: &mut BytecodeScriptService, function: &str) {
    write_line(&format!("run {function}"));
    let id = service.find_function(function).unwrap();
    write_line(if service.execute(id).is_ok() { "done" } else { "stopped" });
}
