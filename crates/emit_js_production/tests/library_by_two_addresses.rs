//! A file of a package's `lib/` imported by its path and by its `package:` URI
//! is two libraries, as in `dart compile js` (FE66), and `..` stops at the root
//! of the package (FE67).
use std::path::{Path, PathBuf};
use std::process::Command;

/// What `dart run` prints, without the names of the two classes `C`, which
/// depend on the level in dart2js.
const EXPECTED: &str = "variables: [1, 0, 1, 0]
through a library beside it: [2, 2, 1, 1]
initializers: [1, [first], [first], 1, [first]]
parts: [named by the part 0, named by the part 1, named by the part 0, 2, 1]
imports of the library: [1, 2, 1, 2]
its own import: 1
the root of the package: true
type tests: [true, false, false, true, false, true, false]
types: [false, false, true, true]
static members: [int, 2, 1]
private members: 1
private members of the other: NoSuchMethodError
cast: TypeError
constants: [false, true, false]
switch: [red, other, dot, other, C<int>, other]
lists: [false, true]
functions: [false, false, true]
";

#[test]
#[ignore = "requires Dart 3.6.2 and Node"]
fn a_library_by_two_addresses() {
    let program = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/native/720_a_library_by_two_addresses/main.dart");
    let dir = std::env::temp_dir().join(format!("dartforge-two-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for level in ["-O1", "-O2", "-O4"] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
        if let Some(sdk) = std::env::var_os("DARTFORGE_DART_SDK") {
            command.arg("--sdk").arg(PathBuf::from(sdk).join("lib"));
        }
        let output = dir.join("main.dart.js");
        let compiled = command
            .args([level.as_ref(), program.as_os_str(), "-o".as_ref()])
            .arg(&output)
            .output()
            .unwrap();
        assert!(
            compiled.status.success(),
            "{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let ran = Command::new("node").arg(&output).output().unwrap();
        let text: String = String::from_utf8_lossy(&ran.stdout)
            .lines()
            .filter(|line| !line.starts_with("names: "))
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(text, EXPECTED, "{level}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
