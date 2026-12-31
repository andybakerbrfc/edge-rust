//! Unit tests for `src/args.rs`.

mod common;

use common::args;
use edge::args::Args;

fn text(args: &Args) -> Vec<&str> {
    (0..args.M_GetArgCount())
        .map(|i| args.M_GetArgument(i).unwrap().to_str().unwrap())
        .collect()
}

fn value<'a>(args: &'a Args, option: &str) -> Option<&'a str> {
    args.M_GetParm(option).map(|v| v.to_str().unwrap())
}

#[test]
fn options_ignore_case() {
    let args = args(&["-Warp", "MAP01"]);
    assert_eq!(args.M_CheckParm("-warp"), Some(1));
    assert_eq!(value(&args, "-WARP"), Some("MAP01"));
    assert!(!args.has("-skill"));
}

#[test]
fn first_of_several_options_is_used() {
    let args = args(&["-skill", "1", "-skill", "2"]);
    assert_eq!(value(&args, "-skill"), Some("1"));
    assert_eq!(args.M_CheckNextParm("-skill", 1), Some(3));
    assert_eq!(args.M_CheckNextParm("-skill", 3), None);
}

#[test]
fn option_at_the_end_has_no_value() {
    assert_eq!(value(&args(&["-warp"]), "-warp"), None);
}

#[test]
fn program_name_is_not_an_option() {
    assert_eq!(args(&[]).M_CheckParm("edge"), None);
}

#[test]
fn switches() {
    assert_eq!(args(&["-sound"]).M_CheckBooleanParm("sound"), Some(true));
    assert_eq!(args(&["-nosound"]).M_CheckBooleanParm("sound"), Some(false));
    assert_eq!(args(&["-nosound", "-sound"]).M_CheckBooleanParm("sound"), Some(true));
    assert_eq!(args(&[]).M_CheckBooleanParm("sound"), None);
}

#[test]
fn response_file_splitting() {
    let file = std::env::temp_dir().join(format!("edge-split-{}", std::process::id()));
    let split = |contents: &str| -> Vec<String> {
        std::fs::write(&file, contents).unwrap();
        let args = Args::M_InitArguments(&[b"edge".to_vec()], file.to_str().map(str::as_bytes)).unwrap();
        text(&args)[1..].iter().map(|word| word.to_string()).collect()
    };
    assert_eq!(split(" -file  a.wad\n\t-fast\r\n"), ["-file", "a.wad", "-fast"]);
    assert_eq!(split("\"my wads/a b.wad\" x"), ["my wads/a b.wad", "x"]);
    assert_eq!(split("pre\"a b\"post"), ["prea bpost"]);
    assert_eq!(split("\"\" x"), ["", "x"]);
    assert!(split("  \n ").is_empty());
    std::fs::remove_file(&file).unwrap();
}

#[test]
fn response_files() {
    let dir = std::env::temp_dir().join(format!("edge-args-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = |name: &str, text: &str| -> String {
        let path = dir.join(name);
        std::fs::write(&path, text).unwrap();
        path.to_str().unwrap().to_owned()
    };
    let simple = file("simple", "-fast -skill 4");
    let at_simple = format!("@{simple}");

    assert_eq!(
        text(&args(&["-a", &at_simple, "-b"])),
        ["edge", "-a", "-fast", "-skill", "4", "-b"]
    );

    // defaults go straight after the program name
    let with_defaults =
        Args::M_InitArguments(&[b"edge".to_vec(), b"-a".to_vec()], Some(simple.as_bytes())).unwrap();
    assert_eq!(text(&with_defaults), ["edge", "-fast", "-skill", "4", "-a"]);

    // a file which includes itself is only read once
    let looped = dir.join("looped");
    std::fs::write(&looped, format!("-x @{}", looped.display())).unwrap();
    assert_eq!(text(&args(&[&format!("@{}", looped.display())])), ["edge", "-x"]);

    // the original's odd ordering after a nested file
    let nested = file("nested", &format!("{at_simple} -last"));
    assert_eq!(
        text(&args(&[&format!("@{nested}")])),
        ["edge", "-fast", "-last", "-skill", "4"]
    );

    std::fs::remove_dir_all(&dir).unwrap();
    let error = Args::M_InitArguments(&[b"edge".to_vec(), at_simple.into_bytes()], None).unwrap_err();
    assert!(error.starts_with("Couldn't open"), "{error}");
}

#[test]
fn description_pairs_options_with_values() {
    assert_eq!(
        args(&["-warp", "MAP01", "-fast"]).M_DebugDumpArgs(),
        ["  edge \n", "  -warp MAP01\n", "  -fast \n"]
    );
}
