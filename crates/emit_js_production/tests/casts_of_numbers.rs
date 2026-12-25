//! `as` between `int`, `double` and `num` on the web, where `1` and `1.0` are
//! the same number: the output is the one of `dart2js` 3.6.2, `-O1` to `-O4`.

use std::path::Path;
use std::process::Command;

const EXPECTED: &str = "\
literal to double 1
literal to int 1
fraction to int TypeError
num to double 1
num to int TypeError
Object to int 2
dynamic to double 3
list of doubles TypeError
list of num TypeError
record (1, 2)
";

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn casts_of_numbers_match_dart2js() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/casts_of_numbers.dart");
    let directory =
        std::env::temp_dir().join(format!("dartforge-casts_of_numbers-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let artifact = directory.join("out.js");
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .arg(level)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        let run = Command::new("node")
            .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
            .arg(&artifact)
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
            EXPECTED,
            "{level}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}
