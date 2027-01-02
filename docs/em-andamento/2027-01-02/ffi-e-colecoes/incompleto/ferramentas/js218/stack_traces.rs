//! The stack trace limit is the one of the page in production, as in dart2js:
//! DDC, and with it the development profile, sets `Error.stackTraceLimit` to
//! `Infinity`, and each error then captures the whole stack when it is made.
//! `stack_traces.dart` writes the number of frames of each kind of trace, with
//! limits that the page sets before and while the program runs.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn successful(output: Output, what: &str) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{what}: {stdout}{stderr}");
    stdout.replace("\r\n", "\n")
}

/// The frames that Node writes for the error that the program does not catch.
/// The handler that the production file installs in Node is left out: a page
/// has none.
fn uncaught(directory: &Path, artifact: &Path) -> usize {
    let prelude = directory.join("uncaught.cjs");
    let text = "globalThis.self = globalThis;\nglobalThis.uncaught = true;\n\
        const on = process.on;\nprocess.on = function(name, f) {\n  \
        return name == 'uncaughtException' ? this : on.call(this, name, f);\n};\n";
    std::fs::write(&prelude, text).unwrap();
    let mut node = Command::new("node");
    let output = node.arg("-r").arg(&prelude).arg(artifact).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8_lossy(&output.stderr);
    assert!(text.contains("the last one"), "{text}");
    text.lines().filter(|l| l.starts_with("    at ")).count()
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn stack_traces_have_the_frames_of_dart2js() {
    let name = format!("dartforge-stack-traces-{}", std::process::id());
    let directory = Scratch(std::env::temp_dir().join(name));
    let directory = directory.0.as_path();
    std::fs::create_dir_all(directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/stack_traces.dart");
    let reference = directory.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O2", "--no-minify", "--no-source-maps"])
        .arg(&source)
        .arg("-o")
        .arg(&reference)
        .output()
        .unwrap();
    successful(output, "dart2js");
    let run = |artifact: &Path, limit: &str| {
        let prelude = directory.join("prelude.cjs");
        let text = format!("globalThis.self = globalThis;\nError.stackTraceLimit = {limit};\n");
        std::fs::write(&prelude, text).unwrap();
        let mut node = Command::new("node");
        let output = node.arg("-r").arg(&prelude).arg(artifact).output().unwrap();
        successful(output, &format!("{} limit {limit}", artifact.display()))
    };
    let limits = ["10", "25", "1"];
    let expected = limits.map(|limit| run(&reference, limit));
    assert!(expected[0].starts_with("depth 30, limit 10\nexception: Plain 10"));
    assert_eq!(uncaught(directory, &reference), 10);
    for (level, ssa) in [("-O1", "1"), ("-O2", "0"), ("-O2", "1"), ("-O4", "1")] {
        let artifact = directory.join(format!("ours{level}-{ssa}.js"));
        let output = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .arg(level)
            .env("DARTFORGE_JSPROD_SSA", ssa)
            .output()
            .unwrap();
        successful(output, level);
        for (limit, expected) in limits.iter().zip(&expected) {
            assert_eq!(&run(&artifact, limit), expected, "{level} {ssa} {limit}");
        }
        assert_eq!(uncaught(directory, &artifact), 10, "{level} {ssa}");
    }
}
