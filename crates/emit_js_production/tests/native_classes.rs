//! Native classes of the browser, against dart2js: the class of an object whose
//! constructor is not a global (a host interface without one, another frame),
//! the static native members and the mocks of native interfaces.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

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
    successful(output, what)
}

fn compile(source: &Path, artifact: &Path, level: &str, ssa: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(source)
        .arg("-o")
        .arg(artifact)
        .arg(level)
        .env("DARTFORGE_JSPROD_SSA", ssa)
        .output()
        .unwrap();
    successful(output, &format!("{level} ssa={ssa}"));
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn native_classes_are_the_ones_of_dart2js() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let source = programs.join("native_classes.dart");
    let prelude = programs.join("native_classes.cjs");
    let directory = Scratch::new("native-classes");
    let reference = directory.0.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O2", "--no-source-maps"])
        .arg(&source)
        .arg("-o")
        .arg(&reference)
        .output()
        .unwrap();
    successful(output, "dart2js");
    let expected = node(&prelude, &reference, "dart2js");
    assert!(expected.contains("frame HTMLDivElement: Node Element HtmlElement DivElement"));
    assert!(expected.contains("tear-off: A,B,C"));
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            let what = format!("{level} ssa={ssa}");
            assert_eq!(node(&prelude, &artifact, &what), expected, "{what}");
        }
    }
}

/// An interface that is not a global of the page (`FontFaceSet` in Chrome 103)
/// has the constructor of the interface above it; its class stays on its own
/// prototype.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn the_class_of_an_inherited_constructor_stays_on_its_prototype() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let source = programs.join("native_classes_fonts.dart");
    let prelude = programs.join("native_classes_fonts.cjs");
    let directory = Scratch::new("native-classes-fonts");
    let reference = directory.0.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O2", "--no-source-maps"])
        .arg(&source)
        .arg("-o")
        .arg(&reference)
        .output()
        .unwrap();
    successful(output, "dart2js");
    let expected = node(&prelude, &reference, "dart2js");
    assert_eq!(
        expected,
        "fonts true false true\ntarget false false true\nspeech false true true\nloaded\n"
    );
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            let what = format!("{level} ssa={ssa}");
            assert_eq!(node(&prelude, &artifact, &what), expected, "{what}");
        }
    }
}

/// The browser hands over objects whose class the program never names: a
/// dynamic use of its members, and a test for a superclass that is not on the
/// object's prototype chain, need that class all the same.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn native_classes_that_nobody_names_are_the_ones_of_dart2js() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let directory = Scratch::new("native-classes-unnamed");
    for (name, host, line) in [
        ("native_classes_unnamed", "unnamed", "text of here 12"),
        ("native_classes_apart", "unnamed", "Response true"),
        ("native_classes_given", "unnamed", "a { } a"),
        ("native_classes_lists", "lists", "a { } 1"),
    ] {
        let prelude = programs.join(format!("native_classes_{host}.cjs"));
        let source = programs.join(format!("{name}.dart"));
        let reference = directory.0.join(format!("{name}.js"));
        let output = Command::new("dart")
            .args(["compile", "js", "-O2", "--no-source-maps"])
            .arg(&source)
            .arg("-o")
            .arg(&reference)
            .output()
            .unwrap();
        successful(output, "dart2js");
        let expected = node(&prelude, &reference, "dart2js");
        assert!(expected.contains(line), "{name}: {expected}");
        let reference = std::fs::read_to_string(&reference).unwrap();
        for level in ["-O1", "-O2", "-O3", "-O4"] {
            for ssa in ["0", "1"] {
                let artifact = directory.0.join(format!("{name}{level}{ssa}.js"));
                compile(&source, &artifact, level, ssa);
                let what = format!("{name} {level} ssa={ssa}");
                assert_eq!(node(&prelude, &artifact, &what), expected, "{what}");
                // No class that dart2js leaves out comes with them.
                let code = std::fs::read_to_string(&artifact).unwrap();
                for class in ["VTTCue", "CSSImportRule"] {
                    assert!(
                        !code.contains(class) || reference.contains(class),
                        "{what}: {class}"
                    );
                }
            }
        }
    }
}

/// An object whose tag throws has no native class. (dart2js lets the error out
/// of the type test.)
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_tag_that_throws_is_no_native_class() {
    let directory = Scratch::new("hostile-tag");
    let prelude = directory.0.join("prelude.cjs");
    let host = "globalThis.self = globalThis; let reads = 0;
class Hostile { get [Symbol.toStringTag]() { reads++; throw new Error('tag'); } }
globalThis.make = () => new Hostile();
globalThis.count = () => reads;\n";
    std::fs::write(&prelude, host).unwrap();
    let source = directory.0.join("main.dart");
    let program = "import 'dart:html'; import 'dart:js_interop';
@JS() external JSAny make(); @JS() external int count();
void main() { for (var i = 0; i < 3; i++) { print((make() as Object) is Node); } print(count()); }\n";
    std::fs::write(&source, program).unwrap();
    for level in ["-O1", "-O4"] {
        let artifact = directory.0.join(format!("ours{level}.js"));
        compile(&source, &artifact, level, "1");
        let text = node(&prelude, &artifact, level);
        assert_eq!(text, "false\nfalse\nfalse\n1\n", "{level}");
    }
}

/// The lookup exists only in a program with a web library.
#[test]
#[ignore = "requires Dart 3.6.2"]
fn a_program_without_a_web_library_has_no_lookup_by_tag() {
    let directory = Scratch::new("no-tag-lookup");
    for (name, program, with) in [
        (
            "interop",
            "import 'dart:js_interop'; @JS() external JSAny make(); \
             void main() { final dynamic o = make(); print(o is List); print(o.name); o.name = 1; o.run(); }",
            false,
        ),
        (
            "web",
            "import 'dart:html'; import 'dart:js_interop'; @JS() external JSAny make(); \
             void main() { print((make() as Object) is Node); }",
            true,
        ),
    ] {
        let source = directory.0.join(format!("{name}.dart"));
        std::fs::write(&source, program).unwrap();
        for level in ["-O1", "-O4"] {
            let artifact = directory.0.join(format!("{name}{level}.js"));
            compile(&source, &artifact, level, "1");
            let text = std::fs::read_to_string(&artifact).unwrap();
            assert_eq!(text.contains("HTML"), with, "{name} {level}");
            assert_eq!(text.contains("WeakSet"), with, "{name} {level}");
        }
    }
}
