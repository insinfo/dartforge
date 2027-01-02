//! JavaScript writes the fields that a wrapper of a Dart object exports, and the
//! analyses of a field by its writes count them (JS346); it reaches every exported
//! member by name, and the minified text keeps those names (JS361). The corpus (1263
//! and 1308) does not see `-O3` and `-O4`, where it accepts any difference, nor the
//! SSA pipeline: no check of these cases is one that a level leaves out, so all print
//! the same.

use std::path::Path;
use std::process::Command;

/// What both versions of `dart2js` print at every level for the case 1263.
const WRITTEN: &str = "\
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

/// The same for the case 1308.
const NAMED: &str = "\
--- whole
opened get 4 set 20
wholeField get 1 set 20
wholeFinal get 3
wholeGet get 5
wholeMethod call 5
wholeOnce get 2
wholeSet set
20 20
--- by constructor
constructorField get 1 set 20
--- single
_hidden get 8 set 20
both get 1 set 22
called call 6
closed get 4 set 20
fromConstant get 5 set 20
singleField get 22 set 20
singleFinal get 3
singleGet get 7
singleMethod call 5
singleOnce get 2
singleSet set
21 20 20 20 9
--- dart export
_hidden get 8 set 20
both get 1 set 22
called call 6
closed get 4 set 20
fromConstant get 5 set 20
singleField get 22 set 20
singleFinal get 3
singleGet get 7
singleMethod call 5
singleOnce get 2
singleSet set
--- heir
_hidden get 8 set 20
both get 1 set 22
called call 6
closed get 4 set 20
fromConstant get 5 set 20
heirField get 2 set 20
mixedField get 1 set 20
singleField get 22 set 20
singleFinal get 3
singleMethod call 5
singleOnce get 2
singleSet set
21 20 20
1 4 3
7
--- mock
_hidden get 8 set 20
both get 7 set 22
called call 6
closed get 4 set 20
fromConstant get 5 set 20
singleField get 22 set 20
singleFinal get 3
singleGet get 7
singleMethod call 5
singleOnce get 2
singleSet set
5 2 3 4 10
";

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_field_written_by_javascript_is_not_known_by_its_dart_writes() {
    prints_at_every_level(
        "1263_fields_that_javascript_writes_through_a_wrapper",
        WRITTEN,
    );
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn an_exported_member_keeps_its_name() {
    prints_at_every_level("1308_names_of_exported_members", NAMED);
}

/// The program `case` of the corpus prints `expected` at every level, with and
/// without the SSA pipeline.
fn prints_at_every_level(case: &str, expected: &str) {
    let directory = std::env::temp_dir().join(format!("dartforge-{case}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../corpus/js/{case}.dart"));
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
            assert_eq!(printed, expected, "{level} ssa {ssa}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
