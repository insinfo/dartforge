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
        .map(|p| if p.is_dir() { p.join("main.dart") } else { p })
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

/// The direct emitter writes a member that only passes on to a field in place
/// of its call. A pipeline that leaves the call is not wrong, only slow, and no
/// other test sees it.
#[test]
#[ignore = "requires the Dart 3.6.2 SDK and Node on PATH"]
fn no_call_of_a_trivial_accessor_stays() {
    let directory = directory("ssa-accessors");
    let program = root()
        .join("crates/emit_js_production/tests/programs")
        .join("ssa_trivial_accessors.dart");
    for level in ["-O2", "-O4"] {
        let (expected, _) = output(&program, &directory, level, false);
        let (actual, _) = output(&program, &directory, level, true);
        assert_eq!(actual, expected, "{level}");
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&program)
            .args([level, "--no-minify", "-o"])
            .arg(directory.join("readable.js"))
            .env("DARTFORGE_JSPROD_SSA", "1")
            .env(
                "DARTFORGE_JSPROD_SSA_REPORT",
                directory.join("readable.txt"),
            )
            .output()
            .unwrap();
        assert!(result.status.success());
        let report = std::fs::read_to_string(directory.join("readable.txt")).unwrap();
        for function in [
            "Holder.inside",
            ".outside",
            ".borrow",
            ".giveBack",
            ".inPool",
        ] {
            assert!(
                (report.lines()).any(|l| l.starts_with("SSA\tok\t") && l.ends_with(function)),
                "{level}: {function} is not of the pipeline"
            );
        }
        let text = std::fs::read_to_string(directory.join("readable.js")).unwrap();
        let calls: Vec<&str> = text
            .lines()
            .map(str::trim_start)
            .filter(|l| l.contains("Passed") && !l.starts_with("get ") && !l.starts_with("set "))
            .collect();
        assert!(calls.is_empty(), "{level}: {calls:#?}");
        // `removeLast` has no native form.
        let slow: Vec<&str> = text
            .lines()
            .filter(|l| {
                l.contains("freePool[$")
                    && l.replace("freePool[$removeLast]", "")
                        .contains("freePool[$")
                    || l.contains("Array.isArray(L$ssa_trivial")
            })
            .collect();
        assert!(slow.is_empty(), "{level}: {slow:#?}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// The text of the function or method `name`, up to its closing brace.
fn body_of<'t>(text: &'t str, name: &str) -> &'t str {
    let head = [format!(" = function {name}("), format!("\n  {name}(")];
    let at = (head.iter())
        .find_map(|h| text.find(h.as_str()))
        .unwrap_or_else(|| panic!("no function {name}"));
    let open = at + text[at..].find('{').unwrap();
    let mut depth = 0;
    for (i, c) in text[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            return &text[at..=open + i];
        }
    }
    panic!("{name} has no end")
}

/// What the direct emitter writes in place of a call, one function for each form
/// (`docs/JS-IR-E-INFERENCIA.md` has the list): the text has the first strings and
/// none of the others, with the pipeline and without it.
#[test]
#[ignore = "requires the Dart 3.6.2 SDK on PATH"]
fn no_form_of_the_direct_emitter_is_lost() {
    type Forms = [(
        &'static str,
        &'static [&'static str],
        &'static [&'static str],
    )];
    const FORMS: &Forms = &[
        (
            "shifted",
            &[">>> 1", "% 100000"],
            &["shrCount", "[$", "+ 100000)"],
        ),
        ("remainders", &["% 5", "% m"], &["[$", "+ 5)"]),
        ("below", &["% 7 + 7) % 7"], &["[$"]),
        ("kindOf", &["other "], &["Missing"]),
        ("throughCast", &["+ 1"], &["trustedCast"]),
        ("compared", &["===", "||", "sameEnough("], &[]),
        ("ofOtherKinds", &[" === ", " == null"], &["dart.equals"]),
        ("boxed", &[".push("], &["Kept", "[$"]),
        ("count", &[".push(", ".length"], &["[$"]),
        ("unchecked", &[], &["changedInPlace"]),
        ("turn", &["& 1"], &["bits"]),
        ("flagsOf", &[".flags"], &["dsend", "dput", "dload"]),
        ("opened", &["failed("], &["throw", "StateError"]),
    ];
    let directory = directory("ssa-forms");
    let program = root().join("corpus/js/410_ssa_formas_do_emissor.dart");
    for level in ["-O2", "-O4"] {
        for on in ["0", "1"] {
            let (script, report) = (directory.join("forms.js"), directory.join("forms.txt"));
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&program)
                .args([level, "--no-minify", "-o"])
                .arg(&script)
                .env("DARTFORGE_JSPROD_SSA", on)
                .env("DARTFORGE_JSPROD_SSA_REPORT", &report)
                .output()
                .unwrap();
            assert!(result.status.success());
            let text = std::fs::read_to_string(&script).unwrap();
            let report = std::fs::read_to_string(&report).unwrap();
            let why = |f: &str| {
                let l = report
                    .lines()
                    .find(|l| l.starts_with("SSA\t") && l.ends_with(&format!(".{f}")));
                l.and_then(|l| l.split('\t').nth(1)).unwrap_or_default()
            };
            for (function, has, has_not) in FORMS {
                let body = body_of(&text, function);
                for s in *has {
                    assert!(body.contains(s), "{level} ssa={on}: no {s} in {body}");
                }
                for s in *has_not {
                    assert!(!body.contains(s), "{level} ssa={on}: {s} in {body}");
                }
                if on == "1" {
                    assert_eq!(why(function), "ok", "{function}");
                }
            }
            // The element read in place, and checked by the method if it is absent.
            let letter = body_of(&text, "letter");
            let expected = if level == "-O4" {
                !letter.contains("[$_get]")
            } else {
                letter.contains(" ?? ")
            };
            assert!(expected, "{level} ssa={on}: {letter}");
            // Versioned for the arrays of JavaScript, by the direct emitter alone.
            let total = body_of(&text, "total");
            assert!(
                total.contains(">= 0") && total.contains("else {"),
                "{total}"
            );
            if on == "1" {
                assert_eq!(why("letter"), "ok");
                assert_eq!(why("total"), "ssa: loop over a typed list");
            }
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
