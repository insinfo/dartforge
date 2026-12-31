//! Classes only tested with `is` leave the name table (`rti_rules::displayable`)
//! and `const` strings that interpolate `int` constants fold
//! (`own_sdk::const_string_value`); every type and string the program
//! prints stays the VM's, with the switches and without them.
//! The reference is dart2js: the class of a list has another name in the VM.

use std::path::Path;
use std::process::Command;

#[path = "support/dart2js.rs"]
mod dart2js;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn is_only_names_matches_dart2js() {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../emit_js/tests/programs/is_only_names.dart");
    let expected = dart2js::printed(&source);
    let directory = std::env::temp_dir().join(format!(
        "dartforge-is_only_names-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    for switch in ["1", "0"] {
        let artifact = directory.join(format!("out{switch}.js"));
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .env("DARTFORGE_JSPROD_IS_ONLY_NAMES", switch)
            .env("DARTFORGE_JSPROD_FOLD_CONST_STRINGS", switch)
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
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
            expected,
            "switches={switch}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}
