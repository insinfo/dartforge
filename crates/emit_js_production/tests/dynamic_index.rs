//! `value[key]` of a `dynamic`, which production calls through `dart.dindex`:
//! each kind of receiver with keys that fit it and keys that do not, twice, as
//! the first read of a type prepares the next ones. The answers and the errors
//! are those of dart2js.

use std::path::{Path, PathBuf};
use std::process::Command;

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn run(prelude: &Path, artifact: &Path) -> String {
    let mut node = Command::new("node");
    let output = node.arg("-r").arg(prelude).arg(artifact).output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{}: {stderr}", artifact.display());
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn an_index_of_any_value_answers_as_dart2js() {
    let name = format!("dartforge-dynamic-index-{}", std::process::id());
    let directory = Scratch(std::env::temp_dir().join(name));
    let directory: &Path = &directory.0;
    std::fs::create_dir_all(directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/dynamic_index.dart");
    let prelude = directory.join("prelude.cjs");
    std::fs::write(&prelude, "globalThis.self = globalThis;\n").unwrap();
    let reference = directory.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O2", "--no-source-maps"])
        .args([source.as_path(), Path::new("-o"), &reference])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "dart2js: {text}");
    let expected = run(&prelude, &reference);
    assert!(expected.contains("10, 20, RangeError"), "{expected}");
    // The highest levels do not check the keys, as in dart2js.
    for (level, index) in [("-O1", "1"), ("-O2", "1"), ("-O2", "0")] {
        let artifact = directory.join(format!("index{level}-{index}.js"));
        let output = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .args([source.as_path(), Path::new("-o"), &artifact])
            .arg(level)
            .env("DARTFORGE_JSPROD_DYNAMIC_INDEX", index)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{level} {index}: {stderr}");
        assert_eq!(run(&prelude, &artifact), expected, "{level} {index}");
    }
}
