//! The SSA pipeline (`DARTFORGE_JSPROD_SSA=1`, `docs/JS-IR-E-INFERENCIA.md`),
//! which is off by default: with it, a program does what it does without it and
//! in the VM. `scripts/prove-js-ssa.sh` is the whole proof.

use std::path::{Path, PathBuf};
use std::process::Command;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn directory(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!("dartforge-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

/// What `source` prints, compiled at `level` with the pipeline `on` or off, and
/// how many functions the pipeline wrote.
fn output(source: &Path, directory: &Path, level: &str, on: bool) -> (String, usize) {
    let (artifact, report) = (directory.join("out.js"), directory.join("report.txt"));
    let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(source)
        .arg(level)
        .arg("-o")
        .arg(&artifact)
        .env("DARTFORGE_JSPROD_SSA", if on { "1" } else { "0" })
        .env("DARTFORGE_JSPROD_SSA_VERIFY", "1")
        .env("DARTFORGE_JSPROD_SSA_REPORT", &report)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{} {level}: {}",
        source.display(),
        String::from_utf8_lossy(&result.stderr)
    );
    let report = std::fs::read_to_string(report).unwrap();
    let written = (report.lines())
        .filter(|l| l.starts_with("SSA\tok\t"))
        .count();
    let run = Command::new("node").arg(&artifact).output().unwrap();
    let text = String::from_utf8_lossy(&run.stdout).into_owned();
    (text + &String::from_utf8_lossy(&run.stderr), written)
}

#[test]
#[ignore = "requires the Dart 3.6.2 SDK and Node on PATH"]
fn the_programs_of_the_pipeline_do_the_same_with_it() {
    let directory = directory("ssa-corpus");
    let mut programs: Vec<PathBuf> = std::fs::read_dir(root().join("corpus/js"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name.contains("_ssa_") || name.starts_with("400_")
        })
        .collect();
    programs.sort();
    assert!(programs.len() >= 6, "{programs:?}");
    for program in &programs {
        for level in ["-O2", "-O3", "-O4"] {
            let (expected, none) = output(program, &directory, level, false);
            let (actual, written) = output(program, &directory, level, true);
            assert_eq!(none, 0);
            assert!(written > 0, "{}: nothing written", program.display());
            assert_eq!(actual, expected, "{} {level}", program.display());
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
#[ignore = "requires Dart 3.6.2 in DART_SDK, Node and Python 3 on PATH"]
fn random_programs_match_the_vm() {
    let directory = directory("ssa-programs");
    let compiler = Path::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
    let run = Command::new("python3")
        .arg(root().join("scripts/fuzz-js-ssa.py"))
        .arg("--bin")
        .arg(compiler.parent().unwrap())
        .arg("--out")
        .arg(&directory)
        .args(["--seed", "1000", "--count", "40"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}{}",
        String::from_utf8_lossy(&run.stdout),
        String::from_utf8_lossy(&run.stderr)
    );
    std::fs::remove_dir_all(directory).unwrap();
}
