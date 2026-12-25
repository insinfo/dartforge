//! The policy is selected by the option, even with an inherited ARC environment.
#![cfg(feature = "native")]

use std::{
    path::Path,
    process::{Command, Output},
};

fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_dartforge"));
    cmd.env("DARTFORGE_MEMORY", "arc");
    cmd
}

fn check(output: Output, expected: &str) {
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n"),
        expected,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn invalid_value_is_rejected_before_loading_the_source() {
    let mut cases = vec![
        vec!["compile-native", "--memory=wrong", "missing.dart"],
        vec!["aot", "missing.dart", "missing.exe", "--memory=wrong"],
    ];
    if cfg!(feature = "jit") {
        cases.extend([
            vec!["run", "--memory=wrong", "missing.dart"],
            vec!["reload", "missing.dart", "--memory=wrong"],
        ]);
    }
    for args in cases {
        let output = cli().args(&args).output().unwrap();
        assert!(!output.status.success());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains("--memory=wrong: the memory policies"),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn aot_only_enables_arc_with_an_explicit_option() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = root.join("tests/fixtures/memory_cli.dart");
    let dir = root.join(format!("../../target/memory-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for arc in [false, true] {
        let exe = dir.join(format!(
            "{}.{}",
            if arc { "arc" } else { "default" },
            if cfg!(windows) { "exe" } else { "bin" }
        ));
        let mut cmd = cli();
        cmd.arg("compile-native")
            .arg(&source)
            .arg("-o")
            .arg(&exe)
            .env("TEMP", &dir)
            .env("TMP", &dir);
        if arc {
            cmd.arg("--memory=arc");
        }
        let output = cmd.output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        check(
            Command::new(exe)
                .env("DARTFORGE_MEMORY", "arc")
                .output()
                .unwrap(),
            if arc { "1\n\n" } else { "0\n\n" },
        );
    }
}

#[cfg(feature = "jit")]
#[test]
#[ignore = "JIT and reload proof with the source-built SDK and LLVM; run in CI"]
fn jit_and_reload_select_the_policy_and_keep_the_program_arguments() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/memory_cli.dart");
    for arc in [false, true] {
        let mut run = cli();
        run.arg("run");
        if arc {
            run.arg("--memory=arc");
        }
        run.arg(&source).arg("--memory=arc");
        check(
            run.output().unwrap(),
            if arc {
                "1\n--memory=arc\n"
            } else {
                "0\n--memory=arc\n"
            },
        );
        for restart in [false, true] {
            let mut reload = cli();
            reload.arg("reload").arg(&source).arg("--once");
            if arc {
                reload.arg("--memory=arc");
            }
            if restart {
                reload.arg("--restart");
            }
            check(
                reload.output().unwrap(),
                if arc { "1\n\n" } else { "0\n\n" },
            );
        }
    }
}

/// The programs of `tests/fixtures/lengths_*.dart`: a length whose size in bytes
/// overflows gives an error, never an object smaller than its length.
#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn lengths_that_overflow_never_give_a_smaller_object() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join(format!("../../target/lengths-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["views", "padding", "insert_all"] {
        let source = root.join(format!("tests/fixtures/lengths_{name}.dart"));
        let expected = std::fs::read_to_string(source.with_extension("txt"))
            .unwrap()
            .replace("\r\n", "\n");
        for options in [&[][..], &["--optimize"], &["--memory=arc"]] {
            let exe = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
            let output = Command::new(env!("CARGO_BIN_EXE_dartforge"))
                .arg("compile-native")
                .arg(&source)
                .args(options)
                .arg("-o")
                .arg(&exe)
                .output()
                .unwrap();
            assert!(
                output.status.success(),
                "{name} {options:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            for stress in ["0", "1"] {
                let mut program = Command::new(&exe);
                check(
                    program.env("DARTFORGE_GC_STRESS", stress).output().unwrap(),
                    &expected,
                );
            }
        }
        if cfg!(feature = "jit") {
            let mut run = Command::new(env!("CARGO_BIN_EXE_dartforge"));
            check(run.arg("run").arg(&source).output().unwrap(), &expected);
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `tests/fixtures/memory_exhausted.dart`: memory that runs out with small objects
/// is an `OutOfMemoryError` the program catches, in each way it can run out.
#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn exhausted_memory_is_an_error_the_program_catches() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join(format!("../../target/exhausted-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = root.join("tests/fixtures/memory_exhausted.dart");
    let expected = std::fs::read_to_string(source.with_extension("txt"))
        .unwrap()
        .replace("\r\n", "\n");
    for options in [
        &[][..],
        &["--optimize"],
        &["--optimize", "--exceptions", "tables"],
        &["--memory=arc"],
    ] {
        let exe = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
        let output = Command::new(env!("CARGO_BIN_EXE_dartforge"))
            .arg("compile-native")
            .arg(&source)
            .args(options)
            .arg("-o")
            .arg(&exe)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{options:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let mut program = Command::new(&exe);
        check(
            program.env("DARTFORGE_HEAP_MAX_MB", "64").output().unwrap(),
            &expected,
        );
    }
    if cfg!(feature = "jit") {
        let mut run = Command::new(env!("CARGO_BIN_EXE_dartforge"));
        run.env("DARTFORGE_HEAP_MAX_MB", "64");
        check(run.arg("run").arg(&source).output().unwrap(), &expected);
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

/// `tests/fixtures/memory_live.dart` keeps more alive than the ceiling of the other
/// tests, so it runs under one of its own, and under the default of the product.
#[test]
#[ignore = "native proof with the source-built SDK and LLVM; run in CI"]
fn a_program_may_keep_hundreds_of_megabytes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = root.join(format!("../../target/live-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(if cfg!(windows) { "main.exe" } else { "main" });
    let output = Command::new(env!("CARGO_BIN_EXE_dartforge"))
        .arg("compile-native")
        .arg(root.join("tests/fixtures/memory_live.dart"))
        .arg("--optimize")
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for ceiling in [Some("1024"), None] {
        let mut program = Command::new(&exe);
        match ceiling {
            Some(mb) => program.env("DARTFORGE_HEAP_MAX_MB", mb),
            None => program.env_remove("DARTFORGE_HEAP_MAX_MB"),
        };
        check(program.output().unwrap(), "6000000 18000009633400\n");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
