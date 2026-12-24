//! `WeakReference` and `Finalizer` in browsers without `WeakRef` and
//! `FinalizationRegistry` (Firefox 78, Safari 11). The program gives the VM's
//! answers with both and without them, deleted before the script is loaded, as
//! with dart2js.

use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn weak_references_work_without_javascript_support() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/weak_references.dart");
    let vm = Command::new("dart")
        .arg("run")
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        vm.status.success(),
        "{}",
        String::from_utf8_lossy(&vm.stderr)
    );
    let vm = String::from_utf8(vm.stdout).unwrap().replace("\r\n", "\n");
    // `-O3` and `-O4` trust the types, like dart2js: the covariant check of
    // the token is only there up to `-O2`.
    let trusted = vm.replace("the token is still checked\n", "");
    assert_ne!(vm, trusted);
    let directory = std::env::temp_dir().join(format!(
        "dartforge-weak_references-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    for level in ["-O1", "-O2", "-O4"] {
        let expected = if level == "-O4" { &trusted } else { &vm };
        for ssa in ["0", "1"] {
            let artifact = directory.join(format!("out{level}{ssa}.js"));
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
            for remove in [
                "",
                "delete globalThis.WeakRef;delete globalThis.FinalizationRegistry;",
            ] {
                let run = Command::new("node")
                    .arg("-e")
                    .arg(format!(
                        "globalThis.self=globalThis;{remove}require(process.argv[1])"
                    ))
                    .arg(&artifact)
                    .output()
                    .unwrap();
                assert!(
                    run.status.success() && run.stderr.is_empty(),
                    "{level} ssa={ssa} {remove}: {}",
                    String::from_utf8_lossy(&run.stderr)
                );
                assert_eq!(
                    &String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
                    expected,
                    "{level} ssa={ssa} {remove}"
                );
            }
        }
    }
    let _ = std::fs::remove_dir_all(&directory);
}
