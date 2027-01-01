//! Production declares only the constant caches that live constants use, and
//! constant records stay canonical by value.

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
fn live_records_keep_canonical_identity_without_unused_library_caches() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/const_record_cache.dart");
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
        "dartforge-const-records-{}-{}",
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
    for minify in [false, false, true] {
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
            // The records are canonical by value (`t$constRecord`): no
            // library calls its cache by text any more, so production
            // declares none.
            assert!(
                production.js.contains("var t$constRecord = "),
                "canonicalization of constant records omitted"
            );
            assert!(
                !production.js.contains(".$constCache"),
                "unused cache emitted"
            );
        }
        assert_eq!(node_output(&production.js), expected, "minify={minify}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
#[ignore = "requires SDK source on PATH"]
fn development_warm_fragments_keep_the_existing_cache_prelude() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../emit_js/tests/programs/const_record_cache.dart");
    dartforge_emit_js::compile_with_options(
        &source,
        None,
        None,
        &Default::default(),
        None,
        dartforge_emit_js::SdkBodies::Outline,
        |analysis| {
            let cache =
                std::cell::RefCell::new(dartforge_emit_js::module::FragmentCache::default());
            let emit = || {
                dartforge_emit_js::emit_program_with_cache(
                    analysis.program,
                    analysis.interner,
                    analysis.table,
                    analysis.core,
                    analysis.outline,
                    analysis.bodies,
                    Some(&cache),
                )
                .map_err(|d| format!("{d:?}"))
            };
            let cold = emit()?;
            assert!(!cache.borrow().is_empty());
            let warm = emit()?;
            assert_eq!(cold.modules, warm.modules);
            assert_eq!(cold.entry, warm.entry);
            let text = cold
                .modules
                .iter()
                .map(|(_, text)| text.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            assert_eq!(
                text.matches(".$constCache = new Map();").count(),
                5,
                "development preserves caches even in record-free libraries"
            );
            Ok(())
        },
    )
    .expect("development cold/warm compilation");
}

/// The tables of constant tear-offs are for constants that two places create:
/// a program whose constants have one place each has neither, and the pair
/// `copy`/`top` brings back the one of the instantiations alone.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn constants_with_one_place_need_no_table() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-constant-sites-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&directory).unwrap();
    let source = directory.join("main.dart");
    let text = |other: &str| {
        format!(
            r#"
X top<X>(X x) => x;
const copy = top;
class Box<T> {{ Box(T value); }}
int Function(int) ofInt() {{
  const onlyInstantiated = top;
  int Function(int) f = onlyInstantiated;
  return f;
}}
T Function(T) runtime<T>() {{
  const local = top;
  return local;
}}
bool captured() {{
  const local = top;
  return identical((() => local)(), top);
}}
String Function(String) ofString() => top;
Box<int> Function(int) box() => Box.new;
int Function(int) other() => {other};
void main() {{
  print(identical(ofInt(), ofInt()));
  print(identical(ofInt(), ofString()));
  print(identical(box(), box()));
  print(identical(ofInt(), other()));
  print(identical(runtime<int>(), runtime<int>()));
  print(runtime<String>()('ok'));
  print(captured());
}}
"#
        )
    };
    for (other, tables) in [("top", false), ("copy", true)] {
        std::fs::write(&source, text(other)).unwrap();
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
        assert_eq!(production.js.contains("t$constInstance"), tables, "{other}");
        assert!(!production.js.contains("t$constTearOff"), "{other}");
        assert!(!production.js.contains("let onlyInstantiated ="));
        assert_eq!(
            node_output(&production.js),
            "true\nfalse\ntrue\ntrue\nfalse\nok\ntrue\n"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// A finished block loses its unread constants while the blocks and the closures
/// around it are still being written: each text has its own positions.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn unread_constants_go_from_blocks_inside_closures_inside_blocks() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../corpus/js/855_generic_constants_that_are_only_instantiated.dart");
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
    assert!(!production.js.contains("dropped"));
    let output = node_output(&production.js);
    assert!(
        output.ends_with("112 125 [0, 0, 1, 10, 2, 20]\n1\n3\n"),
        "{output}"
    );
}
