//! The check of what an `external` member returns, when its type is an open
//! type parameter. The expected output is dart2js's (3.6.2 and 3.14.5, -O1 and
//! -O2; from -O3 up both drop the check).
use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn results_of_type_parameters_are_checked() {
    let program =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/external_result_types");
    let expected = std::fs::read_to_string(program.join("expected.txt"))
        .unwrap()
        .replace("\r\n", "\n");
    let directory =
        std::env::temp_dir().join(format!("dartforge-external-results-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let artifact = directory.join("main.js");
    for level in ["-O1", "-O2"] {
        for ssa in ["0", "1"] {
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .env("DARTFORGE_JSPROD_SSA", ssa)
                .arg(level)
                .arg(program.join("main.dart"))
                .arg("-o")
                .arg(&artifact)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{level} SSA {ssa}: {}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            let result = Command::new("node")
                .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
                .arg(&artifact)
                .output()
                .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&result.stdout).replace("\r\n", "\n"),
                expected,
                "{level} SSA {ssa}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// The erasure of `JSAny?` takes no check from the open ones.
#[test]
#[ignore = "requires the Dart SDK"]
fn open_type_parameters_keep_their_checks() {
    let program = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/programs/external_result_types/main.dart");
    let modules = dartforge_emit_js::compile(&program, None, None)
        .unwrap()
        .modules;
    let text: String = modules
        .into_iter()
        .filter(|(name, _)| name.contains("main"))
        .map(|(_, text)| text)
        .collect();
    for member in ["plain", "nullable", "wrapped"] {
        assert!(
            text.contains(&format!("[_as](source.{member})")),
            "{member} without its check: {text}"
        );
        assert!(
            !text.contains(&format!("[_as](all.{member})")),
            "{member} of JSAny? with a check: {text}"
        );
    }
}
