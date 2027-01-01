//! The JavaScript names of `package:js` members, static and dynamic. The
//! expected output is dart2js's (3.6.2 and 3.14.5, -O1 to -O4); DDC escapes
//! differently.
use std::path::Path;
use std::process::Command;

#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn legacy_names_match_dart2js() {
    matches_dart2js("legacy_interop_names");
}

/// A name given by any constant, and the receiver of a call through an
/// external getter.
#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn legacy_getters_match_dart2js() {
    matches_dart2js("legacy_interop_getters");
}

/// The same calls with arguments that are not simple, and with an `await` among
/// them: who is `this`, and when the getter is read.
#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn legacy_getters_and_later_arguments_match_dart2js() {
    matches_dart2js("legacy_interop_getters_later");
}

/// Who is `this` for a function of JavaScript, with and without an `await`
/// among the arguments: the object it is a member of, or nothing at all when
/// a field, a list or a library of Dart holds it.
#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn legacy_receivers_match_dart2js() {
    matches_dart2js("legacy_interop_receivers");
}

/// A function torn off an object of another page is called as one of this page
/// (dart2js 3.6.2 and 3.14.5 throw `NoSuchMethodError`).
#[test]
#[ignore = "requires the Dart SDK and Node on PATH"]
fn functions_of_another_realm_are_called() {
    matches_dart2js("legacy_interop_realm");
}

fn matches_dart2js(name: &str) {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let program = programs.join(name);
    let expected = std::fs::read_to_string(program.join("expected.txt"))
        .unwrap()
        .replace("\r\n", "\n");
    let directory = std::env::temp_dir().join(format!("dartforge-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let artifact = directory.join("main.js");
    for level in ["-O1", "-O2", "-O3", "-O4"] {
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

/// `JSAny?` is `Object?`: a cast of an external result to it would always
/// pass, and dart2js writes none. `JSAny` still refuses `null`.
#[test]
#[ignore = "requires the Dart SDK"]
fn a_result_of_a_top_type_is_not_checked() {
    let directory =
        std::env::temp_dir().join(format!("dartforge-top-results-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let program = directory.join("main.dart");
    std::fs::write(
        &program,
        "import 'dart:js_interop';\n\
         @JS()\nexternal JSAny? get anything;\n\
         @JS()\nexternal JSAny get something;\n\
         @JS()\nexternal JSFunction get function;\n\
         void main() {\n\
           print(anything);\n  print(something);\n  print(function.callAsFunction());\n\
         }\n",
    )
    .unwrap();
    let modules = dartforge_emit_js::compile(&program, None, None)
        .unwrap()
        .modules;
    std::fs::remove_dir_all(&directory).unwrap();
    let text: String = modules
        .into_iter()
        .filter(|(name, _)| name.contains("main"))
        .map(|(_, text)| text)
        .collect();
    assert!(text.contains("[_as](dart.global.something)"), "{text}");
    assert!(!text.contains("[_as](dart.global.anything)"), "{text}");
    // Only `something` and the function itself are checked, not the call.
    assert!(text.contains(".call()"), "{text}");
    assert_eq!(text.matches("[_as]").count(), 2, "{text}");
}
