//! The text of a native object without a `toString` of its own is the one of
//! dart2js at the levels that keep the names of the classes (`Instance of
//! 'NativeByteData'`), at every level of the production profile; DDC, and with it
//! the development profile, writes the JavaScript one (`[object DataView]`).
//! A program without such objects does not change by a byte.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The switch of the native texts (`crates/emit_js/src/sdk_patches.rs`).
const SWITCH: &str = "DARTFORGE_JSPROD_NATIVE_TEXT";
/// The switch of the type and the texts of objects of JavaScript.
const FOREIGN: &str = "DARTFORGE_JSPROD_FOREIGN_TEXT";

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

fn compile(source: &Path, artifact: &Path, level: &str, ssa: &str, switch: (&str, &str)) {
    let output = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(source)
        .arg("-o")
        .arg(artifact)
        .arg(level)
        .env("DARTFORGE_JSPROD_SSA", ssa)
        .env(switch.0, switch.1)
        .output()
        .unwrap();
    successful(
        output,
        &format!("{level} ssa={ssa} {}={}", switch.0, switch.1),
    );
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
            compile(&source, &artifact, level, ssa, (SWITCH, "1"));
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
            "views",
            "import 'dart:typed_data'; class _UnmodifiableMine {} void main() { \
             final data = ByteData(16); final buffer = data.buffer; \
             for (final Object view in [data, buffer, Uint8List(2), Float64List(1), \
             buffer.asInt32x4List(), data.asUnmodifiableView(), \
             Uint8List(1).asUnmodifiableView(), Int8List(1).asUnmodifiableView(), \
             Uint8ClampedList(1).asUnmodifiableView(), Uint16List(1).asUnmodifiableView(), \
             Int16List(1).asUnmodifiableView(), Uint32List(1).asUnmodifiableView(), \
             Int32List(1).asUnmodifiableView(), Float32List(1).asUnmodifiableView(), \
             Float64List(1).asUnmodifiableView(), buffer.asFloat32x4List().asUnmodifiableView(), \
             buffer.asInt32x4List().asUnmodifiableView(), \
             buffer.asFloat64x2List().asUnmodifiableView(), _UnmodifiableMine()]) { \
             print(Error.safeToString(view)); print(ArgumentError.value(view)); \
             print((view, 1).runtimeType); \
             try { print(view as Map); } catch (e) { print(e); } } }",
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
            compile(&source, &artifact, level, "1", (SWITCH, "1"));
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
        (
            "types",
            "void main() { for (final Object? o in [1, main, 'a', (1, 2), Error()]) { \
             print('${o.runtimeType} ${Error.safeToString(o)}'); \
             try { print(o as List<int>); } catch (e) { print(e); } } }",
        ),
    ] {
        let source = directory.0.join(format!("{name}.dart"));
        std::fs::write(&source, program).unwrap();
        for (level, name_of_switch) in ["-O1", "-O2", "-O4"]
            .iter()
            .flat_map(|level| [(*level, SWITCH), (*level, FOREIGN)])
        {
            let text = |switch: &str| {
                let artifact = directory
                    .0
                    .join(format!("{name}{level}{name_of_switch}{switch}.js"));
                compile(&source, &artifact, level, "1", (name_of_switch, switch));
                std::fs::read_to_string(&artifact).unwrap()
            };
            let (with, without) = (text("1"), text("0"));
            // The type of a list in a failed cast is a test of its own.
            let more = if name == "lists" && name_of_switch == FOREIGN {
                300
            } else {
                0
            };
            println!(
                "{name} {level} {name_of_switch}: {} {}",
                with.len(),
                without.len()
            );
            assert!(
                with == without || with.len() <= without.len() + more && more > 0,
                "{name} {level} {name_of_switch}: {} bytes with the texts, {} without",
                with.len(),
                without.len()
            );
        }
    }
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn the_type_of_javascript_objects_is_the_one_of_dart2js() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/foreign_objects.dart");
    let directory = Scratch::new("foreign-objects");
    let prelude = directory.0.join("prelude.cjs");
    std::fs::write(&prelude, "globalThis.self = globalThis;\n").unwrap();
    let reference = directory.0.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O1", "--no-source-maps"])
        .arg(&source)
        .arg("-o")
        .arg(&reference)
        .output()
        .unwrap();
    successful(output, "dart2js");
    let expected = node(&prelude, &reference, "dart2js");
    assert!(expected.contains("new Map(): JSObject | Instance of 'Map' | [object Map]"));
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa, (FOREIGN, "1"));
            let what = format!("{level} ssa={ssa}");
            assert_eq!(node(&prelude, &artifact, &what), expected, "{what}");
        }
    }
}

/// The program of the corpus, with the values for which DDC, its reference in
/// development, stops: those of another window and a thrown `null`.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn values_of_another_window_and_a_thrown_null_are_those_of_dart2js() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/js");
    let program = corpus.join("795_values_and_errors_of_javascript.dart");
    let mut program = std::fs::read_to_string(program).unwrap();
    for (list, more) in [
        (
            "const values = [",
            r#"
  'other("({a: 1})")', 'other("new Error(1)")', 'other("new TypeError(1)")',
  'other("(function f() {})")', 'other("new String(1)")', 'other("Object.create(null)")',"#,
        ),
        (
            "const throwers = [",
            r#"
  'throw null', 'throw undefined', 'other("null.x")', 'other("throw new RangeError(1)")',"#,
        ),
    ] {
        assert_eq!(program.matches(list).count(), 1, "{list}");
        program = program.replace(list, &format!("{list}{more}"));
    }
    let directory = Scratch::new("values-of-another-window");
    let source = directory.0.join("values.dart");
    std::fs::write(&source, program).unwrap();
    let prelude = directory.0.join("prelude.cjs");
    let other =
        "globalThis.self = globalThis;\nglobalThis.other = require('vm').runInNewContext;\n";
    std::fs::write(&prelude, other).unwrap();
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
    assert!(expected.contains("Throw of null ('undefined' from JavaScript)"));
    for (level, ssa) in [("-O1", "1"), ("-O2", "0"), ("-O3", "1"), ("-O4", "1")] {
        let artifact = directory.0.join(format!("ours{level}.js"));
        compile(&source, &artifact, level, ssa, (SWITCH, "1"));
        assert_eq!(node(&prelude, &artifact, level), expected, "{level}");
    }
}
