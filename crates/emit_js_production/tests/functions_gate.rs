//! Without closures, tear-offs or function types the production rti leaves
//! out its function kinds (`Constants::set_without_functions`); a function
//! type that only a supertype's argument names restarts the round with
//! them. Both programs match the VM, with the gate and without it.
//! The reference is dart2js: the class of a list has another name in the VM.

use std::path::Path;
use std::process::Command;

#[path = "support/dart2js.rs"]
mod dart2js;

fn run(name: &str, directory: &Path) -> Vec<u64> {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../emit_js/tests/programs/{name}.dart"));
    let expected = dart2js::printed(&source);
    let mut sizes = Vec::new();
    for switch in ["1", "0"] {
        let artifact = directory.join(format!("{name}{switch}.js"));
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .env("DARTFORGE_JSPROD_FUNCTIONS_GATE", switch)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        sizes.push(std::fs::metadata(&artifact).unwrap().len());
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
            "{name} DARTFORGE_JSPROD_FUNCTIONS_GATE={switch}"
        );
    }
    sizes
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn function_kinds_match_dart2js() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-functions-gate-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let plain = run("functions_gate_plain", &directory);
    assert!(
        plain[0] < plain[1],
        "the function kinds should fold: {plain:?}"
    );
    let rules = run("functions_gate", &directory);
    assert_eq!(
        rules[0], rules[1],
        "a function type in a rule keeps them: {rules:?}"
    );
    std::fs::remove_dir_all(directory).unwrap();
}
