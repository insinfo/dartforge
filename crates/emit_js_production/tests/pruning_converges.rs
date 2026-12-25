//! The rounds of the closed world close: a program whose rounds do not close
//! runs all the same, as a file without pruning and without the forms of the
//! profile, so its answers alone do not show it. `DARTFORGE_JSPROD_STRICT=1`
//! makes that an error; the differential harness sets it for every program of
//! the corpus.

use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn programs_that_wait_are_pruned() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let directory = std::env::temp_dir().join(format!(
        "dartforge-pruning_converges-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let artifact = directory.join("out.js");
    for source in [
        root.join("tests/programs/waits.dart"),
        root.join("../emit_js/tests/programs/async_state_machine.dart"),
    ] {
        let vm = Command::new("dart").arg("run").arg(&source).output();
        let vm = vm.unwrap();
        assert!(vm.status.success(), "{}", source.display());
        for level in ["-O1", "-O2", "-O4"] {
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&source)
                .arg("-o")
                .arg(&artifact)
                .arg(level)
                .env("DARTFORGE_JSPROD_STRICT", "1")
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{} {level}: {}",
                source.display(),
                String::from_utf8_lossy(&result.stderr)
            );
            let run = Command::new("node")
                .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
                .arg(&artifact)
                .output()
                .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
                String::from_utf8_lossy(&vm.stdout).replace("\r\n", "\n"),
                "{} {level}: {}",
                source.display(),
                String::from_utf8_lossy(&run.stderr)
            );
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
