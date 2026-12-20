//! Nonnegative counter modulo keeps checks and refuses escaping/mutable bindings.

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

/// Whether `f` holds the Euclidean modulo of a literal divisor,
/// `(x % k + k) % k`.
fn euclidean(f: &str) -> bool {
    f.match_indices(" + ").any(|(i, _)| {
        let tail = &f[i + 3..];
        let k: String = tail.chars().take_while(char::is_ascii_digit).collect();
        !k.is_empty()
            && tail[k.len()..].starts_with(&format!(") % {k}"))
            && f[..i].ends_with(&format!(" % {k}"))
    })
}

fn function<'a>(js: &'a str, name: &str) -> &'a str {
    let start = js
        .find(&format!("function {name}("))
        .expect("live function");
    let tail = &js[start..];
    &tail[..tail.find("\n};").expect("function end")]
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn canonical_counters_and_refusals_match_checked_vm_and_o2() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/positive_counter_modulo.dart");
    let oracle = Command::new("dart")
        .arg("run")
        .arg(&source)
        .output()
        .expect("Dart");
    assert!(
        oracle.status.success(),
        "{}",
        String::from_utf8_lossy(&oracle.stderr)
    );
    let expected = String::from_utf8(oracle.stdout)
        .unwrap()
        .replace("\r\n", "\n");
    let directory = std::env::temp_dir().join(format!(
        "dartforge-counter-{}-{}",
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
    assert_eq!(
        node_output(&std::fs::read_to_string(&official).unwrap()),
        expected
    );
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
        if !minify {
            for (name, divisor) in [
                ("canonical", 3),
                ("prefix", 7),
                ("getterBound", 5),
                ("callBound", 5),
                ("userNamedIntrinsic", 11),
                ("maximumDivisor", 1000000000),
                // Refused by the counter pass, but every write keeps the
                // counter non-negative (`i += 1`, `i += 2`, the nested
                // loop, the write in the condition; a divisor above the
                // counter pass's limit): the never-negative locals of
                // `emit_js`'s `nonnegative` give the same raw remainder.
                ("mutated", 3),
                ("nested", 3),
                ("nonunit", 3),
                ("conditionWrite", 3),
                ("oversizedDivisor", 1000000001),
            ] {
                let f = function(&production.js, name);
                assert!(
                    f.contains(&format!("i % {divisor}"))
                        && !f.contains(&format!(" + {divisor}) % {divisor}")),
                    "actual fast path: {name}"
                );
            }
            for name in [
                "negative",
                "shadowed",
                "captured",
                "callback",
                "negativeDivisor",
                "dynamicDivisor",
                "conditionClosure",
            ] {
                // Refused: the SDK's `%`, or the Euclidean modulo of a
                // positive literal divisor (`emit_js`'s literal modulo).
                let f = function(&production.js, name);
                assert!(
                    f.contains("[$modulo](") || euclidean(f),
                    "checked refusal: {name}"
                );
            }
        }
        assert_eq!(node_output(&production.js), expected, "minify={minify}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn zero_divisor_keeps_sdk_dispatch_and_existing_divergence_visible() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/positive_counter_modulo_zero.dart");
    let oracle = Command::new("dart")
        .arg("run")
        .arg(&source)
        .output()
        .expect("Dart");
    assert!(oracle.status.success());
    assert_eq!(
        String::from_utf8(oracle.stdout)
            .unwrap()
            .replace("\r\n", "\n"),
        "zeroError=true\n"
    );
    let options = dartforge_emit_js_production::Options {
        minify: false,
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
    assert!(function(&production.js, "zeroDivisor").contains("i[$modulo](0)"));
    assert_eq!(
        node_output(&production.js),
        "NaN\n",
        "existing SDK Number/int-zero divergence must stay explicit, not counted as VM parity"
    );
}

#[test]
#[ignore = "requires SDK source and Node on PATH; private JS intrinsic unavailable on the VM"]
fn resolved_foreign_intrinsic_refuses_hidden_counter_mutation() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/positive_counter_modulo_foreign.dart");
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
            &dartforge_elements::sdk::LanguageOptions {
                internal_libraries: true,
                ..Default::default()
            },
        )
        .expect("SDK intrinsic compilation");
        if !minify {
            // The SDK's `%` or the Euclidean modulo of the literal divisor,
            // never the counter's raw `%`.
            let f = function(&production.js, "rawMutation");
            assert!(f.contains("i[$modulo](3)") || f.contains("(i % 3 + 3) % 3"));
        }
        assert_eq!(
            node_output(&production.js),
            "[2, 1]\n",
            "the raw mutation reaches a negative counter and must keep Euclidean modulo"
        );
    }
}
