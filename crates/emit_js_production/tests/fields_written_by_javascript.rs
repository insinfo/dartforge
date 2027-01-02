//! JavaScript writes the fields that a wrapper of a Dart object exports, and the
//! analyses of a field by its writes count them (JS346). The corpus (1263) does not
//! see `-O3` and `-O4`, where it accepts any difference, nor the SSA pipeline: no
//! check of that case is one that a level leaves out, so all print the same.

use std::path::Path;
use std::process::Command;

const CASE: &str = "1263_fields_that_javascript_writes_through_a_wrapper";

/// What both versions of `dart2js` print at every level.
const PRINTED: &str = "\
get -
late final: done
1
get -
late final T: done
1
get set
late final below: threw
1
get set
late final exported below: threw
1
late final of an interface: threw
1
get -
42 2 43
42 2
43
44
other
45
";

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_field_written_by_javascript_is_not_known_by_its_dart_writes() {
    let directory = std::env::temp_dir().join(format!("dartforge-{CASE}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../corpus/js/{CASE}.dart"));
    let artifact = directory.join("main.js");
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&source)
                .arg("-o")
                .arg(&artifact)
                .arg(level)
                .env("DARTFORGE_JSPROD_SSA", ssa)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            let run = Command::new("node")
                .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
                .arg(&artifact)
                .output()
                .unwrap();
            assert!(
                run.status.success() && run.stderr.is_empty(),
                "{level} ssa {ssa}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
            let printed = String::from_utf8(run.stdout).unwrap();
            assert_eq!(printed, PRINTED, "{level} ssa {ssa}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
