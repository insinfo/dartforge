//! Constant sets and maps keyed by integral doubles, which only the web takes
//! (`docs/PENDENCIAS.md`, JS46): they compile, in production and in
//! development, and print what `dart2js` 3.6.2 prints. The VM refuses them,
//! so they cannot be programs of the corpus.

use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

fn node_output(js: &str) -> String {
    let mut node = Command::new("node")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Node");
    node.stdin
        .take()
        .unwrap()
        .write_all(format!("globalThis.self=globalThis;\n{js}").as_bytes())
        .unwrap();
    let output = node.wait_with_output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn integral_double_keys_print_what_dart2js_prints() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/web_number_keys.dart");
    let directory = std::env::temp_dir().join(format!(
        "dartforge-web-number-keys-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let official = directory.join("official-O2.js");
    let compiled = Command::new("dart")
        .args(["compile", "js", "-O2"])
        .arg(&source)
        .arg("-o")
        .arg(&official)
        .output()
        .expect("dart2js");
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let expected = node_output(&std::fs::read_to_string(&official).unwrap());
    assert!(expected.starts_with("{0: a}\n"), "{expected}");
    for minify in [false, true] {
        let options = dartforge_emit_js_production::Options {
            minify,
            ..Default::default()
        };
        let production = dartforge_emit_js_production::compile_own_sdk(
            &source,
            None,
            None,
            options,
            &Default::default(),
        )
        .expect("production compilation");
        assert_eq!(node_output(&production.js), expected, "minify={minify}");
    }
    let emitted = dartforge_emit_js::compile(&source, None, None).expect("development compilation");
    let development = directory.join("development");
    dartforge_emit_js::write(
        &emitted,
        &development,
        &dartforge_emit_js::default_dart_sdk_js(),
    )
    .unwrap();
    let run = Command::new("node")
        .arg(development.join("main.mjs"))
        .output()
        .expect("Node");
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let text = String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n");
    assert_eq!(text, expected, "development");
    std::fs::remove_dir_all(directory).unwrap();
}
