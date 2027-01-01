//! A `super()` call to a constructor that does nothing is left out in
//! production (`emit_js`'s `trivial_constructor`); constructors with
//! fields, bodies, arguments, type arguments or mixins still run, and the
//! output matches the VM with the switch and without it.

use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn empty_super_calls_matches_the_vm() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/empty_super_calls.dart");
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
    let expected = String::from_utf8(vm.stdout).unwrap().replace("\r\n", "\n");
    let directory = std::env::temp_dir().join(format!(
        "dartforge-empty_super_calls-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    for (switch, level) in [("1", "-O1"), ("1", "-O4"), ("0", "-O1"), ("0", "-O4")] {
        let artifact = directory.join(format!("out{switch}.js"));
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .arg(level)
            .env("DARTFORGE_JSPROD_EMPTY_SUPER_CALLS", switch)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        if level == "-O1" {
            // Of the three subclasses of `Generic`, one has no type of its own, and
            // `Generic` must give it that of the superclass.
            let js = std::fs::read_to_string(&artifact).unwrap();
            let calls = js
                .matches("L$empty_super_calls.Generic.new.call(this")
                .count();
            assert_eq!(calls, if switch == "1" { 1 } else { 3 }, "{switch}");
        }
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
            "{level} DARTFORGE_JSPROD_EMPTY_SUPER_CALLS={switch}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}
