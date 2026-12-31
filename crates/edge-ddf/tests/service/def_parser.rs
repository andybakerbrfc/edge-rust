//! Unit tests for `src/service/def_parser.rs`.

use edge_ddf::domain::DefKind;
use edge_parse::domain::Strictness;

use crate::common::{error, fields, parse};

#[test]
fn reads_entries_and_fields() {
    let file = parse("<THINGS>\n[Imp:3001]\nspeed = 8;\n[ZOMBIE]\n", Strictness::Strict).unwrap();
    let names: Vec<&str> = file.entries.iter().map(|entry| entry.name.as_str()).collect();
    assert_eq!(names, ["IMP:3001", "ZOMBIE"]);
    assert_eq!((file.kind, file.entries[0].line), (DefKind::Things, 2));
    let field = &file.entries[0].fields[0];
    assert_eq!((field.name.as_str(), field.finished), ("SPEED", true));
    assert_eq!((field.values[0].text.as_str(), field.values[0].line), ("8", 3));
    assert!(file.entries[1].fields.is_empty());
}

#[test]
fn two_plus_signs_extend_an_entry() {
    let file = parse("<THINGS>[++IMP][+IMP]", Strictness::Strict).unwrap();
    let entries: Vec<_> = file.entries.iter().map(|e| (e.name.as_str(), e.extends)).collect();
    assert_eq!(entries, [("IMP", true), ("+IMP", false)]);
}

#[test]
fn commas_separate_values_except_in_brackets() {
    assert_eq!(fields("A=1,b c,D(2,3);"), ["A=1|BC|D(2,3)"]);
}

#[test]
fn defines_replace_whole_values() {
    assert_eq!(fields("#DEFINE Fast 35\nA=FAST,FASTER;"), ["A=35|FASTER"]);
}

#[test]
fn a_define_cannot_be_changed() {
    assert_eq!(error("<THINGS>\n#DEFINE A 1\n#DEFINE a 2\n"), "Redefinition of 'a'");
}

#[test]
fn versions_are_checked_like_in_the_cpp_code() {
    let version = |number: &str| {
        parse(&format!("<THINGS>\n#VERSION {number}\n"), Strictness::Strict)
            .map_err(|error| error.lines().next().unwrap().to_owned())
    };
    let too_new = "This version of EDGE cannot handle this DDF.";
    assert!(version("1.31").is_ok());
    assert!(version("1.35").is_ok());
    assert_eq!(version("2.00").unwrap_err(), too_new);
    assert_eq!(version("x").unwrap_err(), "Badly formed #VERSION directive.");
    // the digits are not added correctly
    assert!(version("1.39").is_ok());
    assert_eq!(version("1.27").unwrap_err(), "Illegal #VERSION number: 1.27");
}

#[test]
fn an_error_says_where_it_is() {
    let error = parse("<THINGS>\n[IMP]\n  A = 1);\n", Strictness::Warn).unwrap_err();
    assert_eq!(
        error,
        "Unexpected `)' bracket.\n\
         Error occurred near line 3 of DDFTHING\n\
         Error occurred in entry: [IMP]\n\
         Line contents:   A = 1);"
    );
}

#[test]
fn mistakes_are_found() {
    for (text, expected) in [
        ("[X]", "DDF: File must start with a tag!"),
        ("<LINES>", "Start tag <THINGS> expected, found <LINES>!"),
        ("<THINGS", "Unclosed <> brackets detected."),
        ("<THINGS>}", "DDF: Encountered '}' without previous '{'."),
        ("<THINGS>{", "Unclosed comments detected."),
        ("<THINGS>[X", "Unclosed [] brackets detected."),
        ("<THINGS>[X]=1;", "Unexpected semicolon `;'."),
        ("<THINGS>[X]=1,", "Unexpected comma `,'."),
        ("<THINGS>[X]A=(1;", "Missing ')' bracket in ddf command."),
        ("<THINGS>[X]A=(1", "Unclosed () brackets detected."),
        ("<THINGS>#DEFINE A", "#DEFINE 'A' as what?!"),
    ] {
        assert!(parse(text, Strictness::Silent).is_err(), "{text}");
        assert_eq!(error(text), expected, "{text}");
    }
}

#[test]
fn some_mistakes_are_only_errors_in_strict_mode() {
    for (text, expected) in [
        ("A=1$;", "DDF: Illegal character '$' found."),
        ("A;", "Badly formed command: Unexpected semicolon `;'"),
        ("A=\"1\n2\";", "Unclosed string detected."),
        ("A=1,2", "Unfinished DDF command on last line."),
    ] {
        fields(text);
        assert_eq!(error(&format!("<THINGS>\n[X]\n{text}")), expected, "{text}");
    }
}

#[test]
fn an_unfinished_field_keeps_its_complete_values() {
    let file = parse("<THINGS>[X]A=1,2", Strictness::Silent).unwrap();
    let field = &file.entries[0].fields[0];
    assert_eq!((field.values.len(), field.finished), (1, false));
}

#[test]
fn white_space_does_not_matter_outside_of_texts() {
    assert_eq!(fields(" M\nY . Speed = Fa st \n er \"a b\" ;"), ["MY.SPEED=FASTERa b"]);
}

#[test]
fn other_characters_in_names_are_ignored() {
    let file = parse("<THINGS> \"x\", = 1; [I=M\"(P]S$P\"<E,>ED=1;", Strictness::Strict).unwrap();
    assert_eq!(file.entries[0].name, "IMP");
    assert_eq!(file.entries[0].fields[0].name, "SPEED");
}

#[test]
fn an_empty_file_is_no_mistake() {
    for text in ["", " // nothing\n", "{ nothing }", "<THINGS>"] {
        assert!(parse(text, Strictness::Strict).unwrap().entries.is_empty(), "{text}");
    }
}
