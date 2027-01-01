//! Unit tests for `src/service/bytecode_script_service.rs`.

use edge_coal::domain::{FunctionId, ScriptError};
use edge_coal::service::{BytecodeScriptService, ScriptService};

use crate::common::{compile, run, service, take_journal, write_line};

const SHOW: &str = "function show(n) = native\nfunction shows(s : string) = native\n";

/// Returns the journal after running `main`.
fn journal_of(script: &str) -> String {
    let mut service = service();
    compile(&mut service, SHOW);
    compile(&mut service, script);
    assert_eq!(take_journal(), "compiled\ncompiled\n");
    run(&mut service, "main");
    take_journal()
}

#[test]
fn later_scripts_use_earlier_ones() {
    let mut service = service();
    compile(&mut service, "module mm { constant one = 1 }");
    compile(&mut service, "function f() : float = { return mm.one }");
    assert_eq!(take_journal(), "compiled\ncompiled\n");
}

#[test]
fn the_last_function_with_a_name_is_found() {
    let mut service = BytecodeScriptService::default();
    let script = b"module a { function f() = { } } module b { function f() = { } }";
    service.compile(script, "script").unwrap();
    assert_eq!(service.find_function("f"), Some(FunctionId(2)));
    assert_eq!(service.find_function("g"), None);
    // the "null function"
    assert_eq!(service.find_function(""), None);
}

#[test]
fn errors_stay_for_later_scripts() {
    let mut service = BytecodeScriptService::default();
    assert_eq!(service.compile(b"nonsense", "script"), Err(ScriptError::Compile));
    assert_eq!(service.compile(b"var a", "script"), Err(ScriptError::Compile));
}

/// C++ crashed.
#[test]
fn the_first_token_can_be_wrong() {
    let mut service = service();
    compile(&mut service, "@\nvar a = 1;");
    assert_eq!(take_journal(), "COAL: script:1: unknown punctuation: @\nerrors\n");
}

#[test]
fn unknown_native_functions_are_errors() {
    let mut service = service();
    compile(&mut service, "module mm { function f() = native }");
    let expected = "COAL: script:1: no such native function: mm.f\n\
                    COAL: script:1: unfinished module (hit EOF)\nerrors\n";
    assert_eq!(take_journal(), expected);
}

#[test]
fn a_native_function_can_be_replaced() {
    let mut service = service();
    service.add_native_function("show", Box::new(|_| Ok(())));
    service.add_native_function(
        "show",
        Box::new(|call| {
            write_line(&format!("new {}", call.number(0)?));
            Ok(())
        }),
    );
    compile(&mut service, "function show(n) = native function main() = { show(5) }");
    run(&mut service, "main");
    assert_eq!(take_journal(), "compiled\nrun main\nnew 5\ndone\n");
}

#[test]
fn an_error_of_a_native_function_stops_the_script() {
    let mut service = service();
    service.add_native_function("fail", Box::new(|_| Err(ScriptError::Run)));
    compile(&mut service, SHOW);
    compile(&mut service, "function fail() = native function main() = { fail(); show(1) }");
    take_journal();
    run(&mut service, "main");
    assert_eq!(take_journal(), "run main\nstopped\n");
}

#[test]
fn texts_keep_their_bytes() {
    let mut service = service();
    let echo = |call: &mut edge_coal::service::NativeCall| {
        let text = call.text(0)?.to_bytes().to_vec();
        write_line(&format!("{text:?}"));
        // ends at the zero
        call.return_text(b"\xe9\0b");
        Ok(())
    };
    service.add_native_function("echo", Box::new(echo));
    let script = b"function echo(s : string) : string = native
        function main() = { echo(echo(\"\xff\")) }";
    service.compile(script, "script").unwrap();
    run(&mut service, "main");
    assert_eq!(take_journal(), "run main\n[255]\n[233]\ndone\n");
}

/// C++ crashed.
#[test]
fn a_function_without_result_is_no_condition() {
    let journal = journal_of("function f() = { } function main() = { if (f()) show(1); }");
    assert!(journal.contains("a function without result was used as value"), "{journal}");
    assert!(journal.ends_with("stopped\n"));
}

/// C++ crashed.
#[test]
fn strings_cannot_use_all_memory() {
    let script = "function main() = { var s : string = \"abc\"; while (1) { s = s + s; } }";
    let journal = journal_of(script);
    assert!(journal.contains("out of memory for strings"), "{journal}");
}

#[test]
fn only_functions_which_exist_are_executed() {
    let mut service = BytecodeScriptService::default();
    assert_eq!(service.execute(FunctionId(0)), Err(ScriptError::Run));
    assert_eq!(service.execute(FunctionId(1)), Err(ScriptError::Run));
}

#[test]
fn disassembly_shows_the_instructions() {
    let mut service = BytecodeScriptService::default();
    service.compile(b"function f(a) : float = { return a + 1 }", "script").unwrap();
    let expected = "Function f()
  000010: NULL      \n  000020: ADD_F     stack[1] + glob[64] -> stack[2]
  000030: MOVE_F    stack[2] -> result
  000040: RET       \n\n";
    assert_eq!(service.disassembly(), expected);
}
