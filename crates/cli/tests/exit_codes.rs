//! The exit codes of the commands that answer as `dart run` and `dart compile`, when the
//! program does not run or compile (CLI04). Those of Dart 3.6.2 and 3.14.5.
#![cfg(feature = "native")]

use std::path::Path;
use std::process::{Command, Output};

const FILES: [(&str, &str); 4] = [
    ("ok.dart", "void main() {}\n"),
    ("type.dart", "void main() { int x = 'a'; print(x); }\n"),
    ("no_main.dart", "int notMain = 1;\n"),
    ("bad.json", "{bad"),
];

/// The program, what comes before it, and the codes of `dart run` and `dart compile`.
const PROGRAMS: [(&str, &str, i32, i32); 7] = [
    ("missing.dart", "", 255, 255),
    ("folder.dart", "", 255, 255),
    ("type.dart", "", 254, 254),
    ("no_main.dart", "", 253, 254),
    ("ok.dart", "--packages=bad.json", 254, 254),
    ("ok.dart", "--packages=none.json", 254, 254),
    ("missing.dart", "--packages=bad.json", 255, 255),
];

const COMPILERS: [&str; 3] = ["aot", "compile-native", "compile-wasm"];

fn project() -> tempfile::TempDir {
    let project = tempfile::tempdir().unwrap();
    std::fs::create_dir(project.path().join("folder.dart")).unwrap();
    for (name, text) in FILES {
        std::fs::write(project.path().join(name), text).unwrap();
    }
    project
}

fn run(directory: &Path, arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .args(arguments)
        .current_dir(directory)
        .output()
        .unwrap()
}

fn check(directory: &Path, arguments: &[&str], code: i32) {
    let output = run(directory, arguments);
    let (out, errors) = (
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr),
    );
    assert_eq!(output.status.code(), Some(code), "{arguments:?}: {errors}");
    // The help is what was asked; anything else is an error.
    let (said, silent) = if code == 0 {
        (out, errors)
    } else {
        (errors, out)
    };
    assert!(!said.is_empty() && silent.is_empty(), "{arguments:?}");
}

#[test]
fn a_program_that_does_not_compile() {
    let project = project();
    for (program, option, _, code) in PROGRAMS {
        for command in COMPILERS {
            let mut arguments = vec![command];
            arguments.extend(Some(option).filter(|o| !o.is_empty()));
            arguments.push(program);
            if command != "aot" {
                arguments.push("-o");
            }
            arguments.push("out");
            check(project.path(), &arguments, code);
            assert!(!project.path().join("out").exists(), "{arguments:?}");
        }
    }
}

#[cfg(feature = "jit")]
#[test]
fn a_program_that_does_not_run() {
    let project = project();
    for (program, option, code, _) in PROGRAMS {
        for command in [
            &["run"][..],
            &["reload", "--once"],
            &["reload", "--once", "--restart"],
        ] {
            let mut arguments = command.to_vec();
            arguments.extend(Some(option).filter(|o| !o.is_empty()));
            arguments.push(program);
            check(project.path(), &arguments, code);
        }
    }
    // Not the program's: an IR that is not there.
    check(project.path(), &["run", "--ir", "missing.ll"], 1);
}

#[test]
fn arguments_that_the_command_does_not_take() {
    let project = project();
    let runners: &[&str] = if cfg!(feature = "jit") {
        &["run", "reload"]
    } else {
        &[]
    };
    for &command in COMPILERS.iter().chain(runners) {
        for arguments in [
            &[][..],
            &["--nope"],
            &["--nope", "ok.dart"],
            &["-", "ok.dart"],
            &["--packages"],
            &["--target", "nope", "ok.dart"],
        ] {
            let arguments = [&[command][..], arguments].concat();
            check(project.path(), &arguments, 64);
        }
        for help in ["--help", "-h"] {
            check(project.path(), &[command, help], 0);
        }
    }
    for arguments in [
        &["aot", "ok.dart"][..],
        &["aot", "ok.dart", "out", "more"],
        &["compile-native", "ok.dart"],
        &["compile-native", "ok.dart", "-o"],
        &["compile-native", "ok.dart", "more", "-o", "out"],
        &["compile-wasm", "ok.dart", "-o", "out", "--cpu", "native"],
    ] {
        check(project.path(), arguments, 64);
    }
}
