//! The exit codes of `run`, `aot`, `compile-native` and `compile-wasm`, those
//! that `dart run`, `dart compile exe` and `dart compile wasm` 3.6.2 and 3.14.5
//! give for the same programs; `compile-js` keeps the 1 of `dart compile js`.
#![cfg(feature = "native")]

use std::path::{Path, PathBuf};
use std::process::Command;

struct Directory(PathBuf);
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn directory(name: &str) -> Directory {
    let d = std::env::temp_dir().join(format!("dartforge-exit-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    Directory(d)
}

fn code(at: &Path, args: &[&str]) -> (Option<i32>, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .args(args)
        .current_dir(at)
        .output()
        .unwrap();
    (
        output.status.code(),
        String::from_utf8_lossy(&output.stderr).into_owned(),
    )
}

#[test]
fn invalid_arguments_end_with_64() {
    let d = directory("usage");
    let mut commands: Vec<&[&str]> = vec![
        &["aot"],
        &["aot", "a.dart", "a.exe", "--nope"],
        &["aot", "a.dart", "a.exe", "--memory=wrong"],
        &["aot", "a.dart", "a.exe", "--target=wrong"],
        &["compile-native", "a.dart"],
        &["compile-wasm"],
        &["compile-wasm", "a.dart", "-o", "a.wasm", "--cpu=native"],
    ];
    if cfg!(feature = "jit") {
        commands.push(&["run"]);
        commands.push(&["run", "--memory=wrong", "a.dart"]);
    }
    for args in commands {
        let (code, stderr) = code(&d.0, args);
        assert_eq!(code, Some(64), "{args:?}: {stderr}");
    }
    assert_eq!(code(&d.0, &["compile-js"]).0, Some(1));
}

#[test]
#[ignore = "requires the Dart 3.6.2 SDK and LLVM"]
fn refused_programs_and_programs_that_ran() {
    let d = directory("programs");
    let write = |name: &str, text: &str| std::fs::write(d.0.join(name), text).unwrap();
    write("type.dart", "void main() { int x = 'a'; }");
    write("syntax.dart", "void main( {");
    write("import.dart", "import 'nope.dart'; void main() {}");
    write("no_main.dart", "int notMain = 1;");
    write("ok.dart", "void main() {}");
    write("throw.dart", "void main() { throw 'x'; }");
    write("exit.dart", "import 'dart:io'; void main() { exit(3); }");
    write(
        "code.dart",
        "import 'dart:io'; void main() { exitCode = 7; }",
    );
    write("bad.json", "{bad");
    std::fs::create_dir(d.0.join("folder.dart")).unwrap();
    // The program, the code of `run`, of the compilers and of `compile-js`.
    for (program, run, compile, js) in [
        ("type.dart", 254, 254, 1),
        ("syntax.dart", 254, 254, 1),
        ("import.dart", 254, 254, 1),
        ("missing.dart", 255, 255, 1),
        ("folder.dart", 255, 255, 1),
        ("no_main.dart", 253, 254, 0),
        ("throw.dart", 255, 0, 0),
        ("exit.dart", 3, 0, 0),
        ("code.dart", 7, 0, 0),
        ("ok.dart", 0, 0, 0),
    ] {
        let mut commands: Vec<(Vec<&str>, i32)> = vec![
            (vec!["aot", program, "a.exe"], compile),
            (vec!["compile-native", program, "-o", "n.exe"], compile),
            (vec!["compile-wasm", program, "-o", "w.wasm"], compile),
            (vec!["compile-js", program, "-o", "js"], js),
        ];
        if cfg!(feature = "jit") {
            commands.push((vec!["run", program], run));
        }
        for (args, expected) in commands {
            let (code, stderr) = code(&d.0, &args);
            assert_eq!(code, Some(expected), "{args:?}: {stderr}");
        }
    }
    let mut commands = vec![vec!["aot", "ok.dart", "a.exe"]];
    if cfg!(feature = "jit") {
        commands.push(vec!["run"]);
    }
    for packages in ["bad.json", "none.json"] {
        for command in &commands {
            let mut args = command.clone();
            args.extend(["--packages", packages]);
            if command[0] == "run" {
                args.push("ok.dart");
            }
            let (code, stderr) = code(&d.0, &args);
            assert_eq!(code, Some(254), "{args:?}: {stderr}");
            assert!(stderr.contains(packages), "{args:?}: {stderr}");
        }
    }
}
