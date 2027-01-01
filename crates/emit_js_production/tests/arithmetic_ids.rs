//! The class-name table's ids are decoded by arithmetic on the character
//! codes (`own_sdk::name_table`); every name that `241_class_name_table_front_coding`
//! prints (more classes than one-character ids) is the VM's, with the switch
//! and without it.
//! The reference is dart2js: the class of a list has another name in the VM.

use std::path::Path;
use std::process::Command;

#[path = "support/dart2js.rs"]
mod dart2js;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn arithmetic_ids_match_dart2js() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/js/241_class_name_table_front_coding.dart");
    let expected = dart2js::printed(&source);
    let directory = std::env::temp_dir().join(format!(
        "dartforge-arithmetic_ids-{}-{}",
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
            .env("DARTFORGE_JSPROD_ARITHMETIC_IDS", switch)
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
            "DARTFORGE_JSPROD_ARITHMETIC_IDS={switch}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}
