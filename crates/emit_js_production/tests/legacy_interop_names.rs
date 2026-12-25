//! The JavaScript names of `package:js` members, static and dynamic. The
//! expected output is dart2js's (3.6.2 and 3.14.5, -O1 to -O4), with
//! `package:js` in the place of `annotations.dart`; DDC escapes differently.
use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn legacy_names_match_dart2js() {
    let program = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/legacy_interop_names");
    let expected = std::fs::read_to_string(program.join("expected.txt"))
        .unwrap()
        .replace("\r\n", "\n");
    let directory =
        std::env::temp_dir().join(format!("dartforge-legacy-names-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let artifact = directory.join("main.js");
    for level in ["-O1", "-O2", "-O4"] {
        for ssa in ["0", "1"] {
            let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .env("DARTFORGE_JSPROD_SSA", ssa)
                .arg(level)
                .arg(program.join("main.dart"))
                .arg("-o")
                .arg(&artifact)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{level} SSA {ssa}: {}{}",
                String::from_utf8_lossy(&result.stdout),
                String::from_utf8_lossy(&result.stderr)
            );
            let result = Command::new("node")
                .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
                .arg(&artifact)
                .output()
                .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&result.stdout).replace("\r\n", "\n"),
                expected,
                "{level} SSA {ssa}: {}",
                String::from_utf8_lossy(&result.stderr)
            );
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
#[ignore = "requires the Dart SDK"]
fn legacy_names_in_development() {
    let program =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/legacy_interop_names/main.dart");
    let modules = dartforge_emit_js::compile(&program, None, None)
        .unwrap()
        .modules;
    let text: String = modules.into_iter().map(|(_, text)| text).collect();
    for access in [
        r#"["class"]: 1"#,
        r#"o["class"] = 4"#,
        "dart.global.counter.plus(...args)",
        "k._secret = 5",
        "k.a.b.c",
        "._secret : dart.dload(",
    ] {
        assert!(text.contains(access), "missing {access} in {text}");
    }
    assert!(!text.contains("k._prototype"), "{text}");
}
