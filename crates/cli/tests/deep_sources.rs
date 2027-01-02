//! The commands do not depend on the stack of the main thread: 1 MB on Windows,
//! and as little here on the other systems. A source is accepted up to the limits
//! of the parser and refused beyond them; it never ends the process.
use std::process::{Command, Output};

/// Runs `dartforge` with `arguments` over a file with `source`.
fn dartforge(name: &str, source: &str, arguments: &[&str]) -> Output {
    let file = std::env::temp_dir().join(format!("dartforge-{name}-{}.dart", std::process::id()));
    std::fs::write(&file, source).unwrap();
    let dartforge = env!("CARGO_BIN_EXE_dartforge");
    let mut command = if cfg!(windows) {
        Command::new(dartforge)
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", "ulimit -s 1024 && exec \"$0\" \"$@\"", dartforge]);
        c
    };
    let out = file.with_extension("out");
    let done = command
        .args(arguments.iter().map(|a| match *a {
            "FILE" => file.as_os_str(),
            "OUT" => out.as_os_str(),
            a => a.as_ref(),
        }))
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&file);
    let _ = std::fs::remove_file(&out);
    let _ = std::fs::remove_dir_all(&out);
    done
}

#[test]
fn the_formatter_takes_a_file_with_deep_nesting() {
    let source = "void main() {\n".to_string() + &"{".repeat(480) + "f();" + &"}".repeat(480);
    let arguments = ["format", "-o", "none", "FILE"];
    let done = dartforge("deep", &(source + "\n}\n"), &arguments);
    let text = String::from_utf8_lossy(&done.stdout);
    assert!(done.status.success(), "{done:?}");
    assert!(text.contains("Formatted 1 file (1 changed)"), "{text}");
}

/// Each kind of level that the SDK's parser does not count, `n` times.
fn kinds(n: usize) -> [(&'static str, String); 7] {
    let r = |s: &str| s.repeat(n);
    [
        ("operators", format!("print({}true);", r("!"))),
        ("conditionals", format!("print({}1);", r("t ? 1 : "))),
        ("elements", format!("print([{}1]);", r("if (t) "))),
        (
            "types",
            format!("{}int{}? x; print(x);", r("List<"), r(">")),
        ),
        (
            "patterns",
            format!("if (o case {}_{}) print(1);", r("["), r("]")),
        ),
        ("assignments", format!("int a; {}1; print(a);", r("a = "))),
        ("throws", format!("int a; a = {}1;", r("throw "))),
    ]
}

/// Runs `arguments` over `levels` levels of `kind`, which are accepted or, when
/// they do not fit, refused with the error of a file that is too nested.
fn check(kind: &str, text: &str, levels: usize, fits: bool, arguments: &[&str]) {
    let source = format!("void main() {{ bool t = 1 > 0; Object? o = t; {text} }}\n");
    let command = arguments[0];
    let done = dartforge(&format!("{command}-{kind}-{levels}"), &source, arguments);
    let said =
        String::from_utf8_lossy(&done.stdout).into_owned() + &String::from_utf8_lossy(&done.stderr);
    let end: String = said.chars().take(400).collect();
    let what = format!("{command} of {levels} {kind}: {:?} {end}", done.status);
    // A signal has no code, and the end of a process that Windows stops is not
    // one of these.
    let code = done.status.code();
    assert!(code.is_some_and(|c| (0..256).contains(&c)), "{what}");
    assert!(!said.contains("overflowed its stack"), "{what}");
    assert!(!said.contains("panicked"), "{what}");
    assert_eq!(said.contains("too many nested"), !fits, "{what}");
    assert!(fits || !done.status.success(), "{what}");
}

#[test]
fn the_formatter_accepts_or_refuses_deep_sources_of_every_kind() {
    for (levels, fits) in [(520, true), (2_600, false), (100_000, false)] {
        for (kind, text) in kinds(levels) {
            // The formatter reads the operators without recursion, and the
            // splitter takes as long as that of `dart format` with so many types
            // or assignments.
            if kind == "operators" || (fits && matches!(kind, "types" | "assignments")) {
                continue;
            }
            check(kind, &text, levels, fits, &["format", "-o", "none", "FILE"]);
        }
    }
}

#[test]
#[ignore = "requires the Dart 3.6.2 SDK and oracle on PATH"]
fn commands_accept_or_refuse_deep_sources_of_every_kind() {
    for (levels, fits) in [(4_900, true), (5_200, false), (100_000, false)] {
        for (kind, text) in kinds(levels) {
            for arguments in [
                &["compile-js", "FILE", "-o", "OUT"][..],
                &["analyze", "FILE"],
            ] {
                check(kind, &text, levels, fits, arguments);
            }
        }
    }
}
