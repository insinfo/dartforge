//! The text of a `StackTrace` begins as in dart2js (JS195). The JavaScript
//! error that carries a thrown Dart object had the name `Error`, so the
//! browser wrote an `Error` line (`Error: <text>` in Node) at the top of
//! `stack`; dart2js's wrapper has an empty name, and the line is empty in
//! Chrome and the Dart text in Node. The test compares with dart2js on the
//! same Node, whose engine decides that first line.
use std::path::{Path, PathBuf};
use std::process::Command;

fn scratch(label: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-{label}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

fn node(artifact: &Path) -> String {
    let run = Command::new("node").arg(artifact).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n")
}

#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn the_first_line_of_a_stack_trace_is_the_one_of_dart2js() {
    let directory = scratch("stack-trace-text");
    let source = directory.join("main.dart");
    std::fs::write(
        &source,
        r#"void fail(int kind) {
  if (kind == 0) throw UnimplementedError('x');
  if (kind == 1) throw ArgumentError('y');
  if (kind == 2) throw 'text';
  throw StateError('z');
}

void main() {
  for (var k = 0; k < 4; k++) {
    try {
      fail(k);
    } catch (e, s) {
      final first = s.toString().split('\n').first;
      print('$k [${first.trim().startsWith('at ') ? 'at ...' : first}]');
    }
  }
}
"#,
    )
    .unwrap();
    let official = directory.join("official.js");
    let compiled = Command::new("dart")
        .args(["compile", "js", "-O2", "-o"])
        .arg(&official)
        .arg(&source)
        .output()
        .expect("dart2js");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let expected = node(&official);
    assert!(!expected.contains("[Error"), "{expected}");
    for level in ["-O1", "-O2", "-O4"] {
        let artifact = directory.join(format!("main{level}.js"));
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .arg(level)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{level}: {}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(node(&artifact), expected, "{level}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}
