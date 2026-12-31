//! The reference of a program that writes the type of a list, whose class is
//! `JSArray` in dart2js and in the production profile, and `List` in the VM.

use std::path::Path;
use std::process::Command;

/// What `dart2js -O1`, the level that keeps the names of the classes, prints.
pub fn printed(source: &Path) -> String {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-dart2js-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let artifact = directory.join("reference.js");
    let compiled = Command::new("dart")
        .args(["compile", "js", "-O1", "--no-source-maps", "-o"])
        .arg(&artifact)
        .arg(source)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}{}",
        String::from_utf8_lossy(&compiled.stdout),
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = Command::new("node")
        .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
        .arg(&artifact)
        .output()
        .unwrap();
    let _ = std::fs::remove_dir_all(&directory);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n")
}
