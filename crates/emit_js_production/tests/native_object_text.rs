//! The text of a native object without a `toString` of its own is the one of
//! dart2js at the levels that keep the names of the classes (`Instance of
//! 'NativeByteData'`), at every level of the production profile; DDC, and with it
//! the development profile, writes the JavaScript one (`[object DataView]`).
//! A program without such objects does not change by a byte.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The switch of the native texts (`crates/emit_js/src/sdk_patches.rs`).
const SWITCH: &str = "DARTFORGE_JSPROD_NATIVE_TEXT";

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let id = std::process::id();
        let path = std::env::temp_dir().join(format!("dartforge-{name}-{id}"));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn successful(output: Output, what: &str) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{what}: {stdout}{stderr}");
    stdout.replace("\r\n", "\n")
}

fn node(prelude: &Path, artifact: &Path, what: &str) -> String {
    let mut run = Command::new("node");
    let output = run.arg("-r").arg(prelude).arg(artifact).output().unwrap();
    assert!(
        output.stderr.is_empty(),
        "{what}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    successful(output, what)
}

fn compile(source: &Path, artifact: &Path, level: &str, ssa: &str, switch: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(source)
        .arg("-o")
        .arg(artifact)
        .arg(level)
        .env("DARTFORGE_JSPROD_SSA", ssa)
        .env(SWITCH, switch)
        .output()
        .unwrap();
    successful(output, &format!("{level} ssa={ssa} {SWITCH}={switch}"));
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn the_text_of_native_objects_is_the_one_of_dart2js() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let source = programs.join("native_object_text.dart");
    let prelude = programs.join("native_object_text.cjs");
    let directory = Scratch::new("native-object-text");
    let reference = directory.0.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O2", "--no-minify", "--no-source-maps"])
        .arg(&source)
        .arg("-o")
        .arg(&reference)
        .output()
        .unwrap();
    successful(output, "dart2js");
    let expected = node(&prelude, &reference, "dart2js");
    assert!(expected.contains("data: Instance of 'NativeByteData'"));
    assert!(expected.contains("MouseEvent: Instance of 'MouseEvent'"));
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa, "1");
            let what = format!("{level} ssa={ssa}");
            assert_eq!(node(&prelude, &artifact, &what), expected, "{what}");
        }
    }
}

/// `NativeByteData` leaves a program with typed lists and no `ByteData`, but not
/// when JavaScript code can hand it a `DataView`.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_data_view_that_only_javascript_creates_has_its_class() {
    let directory = Scratch::new("foreign-data-view");
    let prelude = directory.0.join("prelude.cjs");
    std::fs::write(&prelude, "globalThis.self = globalThis;\n").unwrap();
    for (name, program) in [
        (
            "interop",
            "import 'dart:js_interop'; import 'dart:typed_data'; \
             @JS('eval') external JSAny? evaluate(String s); \
             void main() { print(Uint8List(2)); \
             final o = evaluate('new DataView(new ArrayBuffer(3))') as Object; \
             print('$o ${o is TypedData} ${o is TypedData ? o.lengthInBytes : 0} ${o is Uint8List}'); \
             print((evaluate('new DataView(new ArrayBuffer(5))') as JSDataView).toDart.lengthInBytes); }",
        ),
        (
            "typed",
            "import 'dart:typed_data'; void main() { final TypedData t = Uint8List(2); \
             print('$t ${t.lengthInBytes} ${t is Uint8List}'); \
             final TypedData d = Uint8List(4).buffer.asByteData(1); print('$d ${d.lengthInBytes}'); }",
        ),
    ] {
        let source = directory.0.join(format!("{name}.dart"));
        std::fs::write(&source, program).unwrap();
        let reference = directory.0.join(format!("{name}.reference.js"));
        let output = Command::new("dart")
            .args(["compile", "js", "-O2", "--no-minify", "--no-source-maps"])
            .arg(&source)
            .arg("-o")
            .arg(&reference)
            .output()
            .unwrap();
        successful(output, "dart2js");
        let expected = node(&prelude, &reference, "dart2js");
        assert!(
            expected.contains("Instance of 'NativeByteData'"),
            "{expected}"
        );
        for level in ["-O1", "-O4"] {
            let artifact = directory.0.join(format!("{name}{level}.js"));
            compile(&source, &artifact, level, "1", "1");
            assert_eq!(node(&prelude, &artifact, level), expected, "{name} {level}");
        }
    }
}

#[test]
#[ignore = "requires Dart 3.6.2"]
fn a_program_without_native_objects_does_not_change() {
    let directory = Scratch::new("without-native-objects");
    for (name, program) in [
        ("hello", "void main() { print('hello'); }"),
        (
            "texts",
            "class A {} void main() { Object o = A(); print('$o ${[1, o]} ${{1: o}}'); }",
        ),
        (
            "lists",
            "import 'dart:typed_data'; void main() { final l = Uint8List(4); l[1] = 2; \
             print('$l ${Float64List.fromList([1.5])} ${l.sublist(1)}'); }",
        ),
    ] {
        let source = directory.0.join(format!("{name}.dart"));
        std::fs::write(&source, program).unwrap();
        for level in ["-O1", "-O2", "-O4"] {
            let text = |switch: &str| {
                let artifact = directory.0.join(format!("{name}{level}{switch}.js"));
                compile(&source, &artifact, level, "1", switch);
                std::fs::read_to_string(&artifact).unwrap()
            };
            let (with, without) = (text("1"), text("0"));
            assert!(
                with == without,
                "{name} {level}: {} bytes with the texts, {} without",
                with.len(),
                without.len()
            );
        }
    }
}
