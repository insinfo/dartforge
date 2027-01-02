//! A member with `dart2js:parameter:check` checks what it receives also at `-O3` and
//! `-O4`, which leave the implicit checks out, and one with `dart2js:parameter:trust`
//! takes any value from a dynamic write also at `-O1` and `-O2` (JS319). The program
//! prints what `dart2js` prints at the same level.

use std::path::Path;
use std::process::Command;

/// What the script prints in Node, without an error.
fn run(script: &Path) -> String {
    let run = Command::new("node")
        .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
        .arg(script)
        .output()
        .unwrap();
    assert!(
        run.status.success() && run.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap()
}

/// What the program prints after `compiler`, which writes `artifact`.
fn printed(compiler: &mut Command, artifact: &Path) -> String {
    let result = compiler.arg("-o").arg(artifact).output().unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    run(artifact)
}

#[test]
#[ignore = "requires Dart 3.6.2 (with dart compile js) and Node on PATH"]
fn a_member_checks_its_parameters_as_its_pragma_says() {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/parameter_pragmas.dart");
    let directory = std::env::temp_dir().join(format!(
        "dartforge-parameter-pragmas-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        let expected = printed(
            Command::new("dart")
                .args(["compile", "js", "--no-source-maps", level])
                .arg(&source),
            &directory.join("reference.js"),
        );
        // The last line of the program: the whole of it ran.
        assert!(expected.contains("\nplain function: "), "{expected}");
        for ssa in ["0", "1"] {
            let ours = printed(
                Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                    .arg(&source)
                    .arg(level)
                    .env("DARTFORGE_JSPROD_SSA", ssa),
                &directory.join("main.js"),
            );
            assert_eq!(ours, expected, "{level} ssa={ssa}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
