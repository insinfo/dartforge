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
        "fonts true false true\ntarget false false true\nspeech false true true\nloaded\nloaded\nvoices 0\n"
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

/// Interop needs the lookup even when the program has no DOM library.
#[test]
#[ignore = "requires Dart 3.6.2"]
fn only_dom_and_interop_programs_need_lookup_by_tag() {
    let directory = Scratch::new("no-tag-lookup");
    for (name, program, with) in [
        ("plain", "void main() { print([1]); }", false),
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
            assert_eq!(text.contains("WeakSet"), name != "plain", "{name} {level}");
            if (with, level) == (false, "-O1") {
                for helper in ["adoptRead", "adoptNative"] {
                    assert!(!text.contains(helper), "{name} {helper}");
                }
            }
        }
    }
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn interop_alone_keeps_the_native_list_peers() {
    let directory = Scratch::new("JS190_minimal");
    let prelude = directory.0.join("prelude.cjs");
    let source = directory.0.join("main.dart");
    std::fs::write(
        &prelude,
        r#"globalThis.self = globalThis;
const vm = require('node:vm');
const frame = vm.createContext({});
globalThis.other = source => vm.runInContext(source, frame);
"#,
    )
    .unwrap();
    std::fs::write(
        &source,
        r#"import 'dart:js_interop';

@JS() external JSAny other(String source);

void check(Object o) {
  print(o is List);
  print(o);
  if (o is List) print(o[0]);
}

void main() {
  check(other('new Uint8Array([1])'));
  check(other('[1]'));
}
"#,
    )
    .unwrap();
    let expected = "true\n[1]\n1\ntrue\n[1]\n1\n";
    for level in ["-O1", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            assert_eq!(
                node(&prelude, &artifact, level),
                expected,
                "{level} ssa={ssa}"
            );
        }
    }
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn foreign_arrays_install_their_peer_on_first_dispatch() {
    let directory = Scratch::new("JS190");
    let prelude = directory.0.join("prelude.cjs");
    let source = directory.0.join("main.dart");
    std::fs::write(
        &prelude,
        r#"globalThis.self = globalThis;
const vm = require('node:vm');
const frame = vm.createContext({});
globalThis.other = source => vm.runInContext(source, frame);
"#,
    )
    .unwrap();
    std::fs::write(
        &source,
        r#"import 'dart:js_interop';
import 'dart:typed_data';

@JS()
external JSAny other(String source);

void show(Object value) {
  print(value is List);
  print(value is Uint8List);
  print(value);
  if (value is List) print(value[0]);
}

void main() {
  // The test of type comes first.
  final Object first = other('[5, 6]');
  if (first is List) print(first.length);
  print(other('[1]'));
  print('${other('[2, 3]')}');
  show(other('new Uint8Array([42])'));
  show(other('[7]'));
  show(other('new Float64Array([1.5])'));
}
"#,
    )
    .unwrap();
    let expected =
        "2\n[1]\n[2, 3]\ntrue\ntrue\n[42]\n42\ntrue\nfalse\n[7]\n7\ntrue\nfalse\n[1.5]\n1.5\n";
    for level in ["-O1", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            assert_eq!(
                node(&prelude, &artifact, level),
                expected,
                "{level} ssa={ssa}"
            );
        }
    }
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn proxies_cannot_forge_dart_dispatch_symbols() {
    let directory = Scratch::new("JS191");
    let prelude = directory.0.join("prelude.cjs");
    let source = directory.0.join("main.dart");
    std::fs::write(&prelude, r#"globalThis.self = globalThis;"#).unwrap();
    std::fs::write(
        &source,
        r#"import 'dart:js_interop';

@JS('eval')
external JSAny evaluate(String source);

class Box {
  bool operator ==(Object other) => other is Box;
  int get hashCode => 1;
}

void check(Object value) {
  print(value == value);
  print(value == Box());
  print(value is List);
  print(value is Box);
  print(value is List<int>);
  try {
    print(value as List);
  } catch (e) {
    print(e is TypeError);
  }
}

void main() {
  check(evaluate("({})"));
  check(evaluate('new Proxy({}, {get: () => 1})'));
  check(evaluate('new Proxy({}, {get: () => true})'));
  check(evaluate('new Proxy({}, {get: () => () => true})'));
  check(Box());
}
"#,
    )
    .unwrap();
    let expected = "true\nfalse\nfalse\nfalse\nfalse\ntrue\ntrue\nfalse\nfalse\nfalse\nfalse\ntrue\ntrue\nfalse\nfalse\nfalse\nfalse\ntrue\ntrue\nfalse\nfalse\nfalse\nfalse\ntrue\ntrue\ntrue\nfalse\ntrue\nfalse\ntrue\n";
    for level in ["-O1", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            assert_eq!(
                node(&prelude, &artifact, level),
                expected,
                "{level} ssa={ssa}"
            );
        }
    }
}

/// A list of another window works as in dart2js whatever way it becomes a `List`:
/// an implicit conversion, an argument of a dynamic call, a function that
/// JavaScript calls, `toDart`. `-O3` and `-O4` do not check these, and only look for
/// its class (JS353).
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_list_of_another_window_is_a_list_however_it_comes() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let source = programs.join("foreign_lists.dart");
    let prelude = programs.join("foreign_lists.cjs");
    let directory = Scratch::new("JS190-entries");
    let reference = directory.0.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O4", "--no-source-maps"])
        .arg(&source)
        .arg("-o")
        .arg(&reference)
        .output()
        .unwrap();
    successful(output, "dart2js");
    let expected = node(&prelude, &reference, "dart2js");
    assert_eq!(expected.lines().count(), 47, "{expected}");
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            assert_eq!(
                node(&prelude, &artifact, level),
                expected,
                "{level} ssa={ssa}"
            );
        }
    }
}

/// An array of another window has its class from the place where it comes into the
/// program: a parameter that a subclass narrows gets it with no conversion, and no level
/// above `-O2` checks it (JS370).
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_value_of_another_window_has_its_class_where_it_comes_in() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs/foreign_values");
    let source = programs.join("main.dart");
    let prelude = programs.join("prelude.cjs");
    let directory = Scratch::new("JS370");
    let reference = directory.0.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O4", "--no-source-maps"])
        .arg(&source)
        .arg("-o")
        .arg(&reference)
        .output()
        .unwrap();
    successful(output, "dart2js");
    let expected = node(&prelude, &reference, "dart2js");
    assert_eq!(expected.lines().count(), 83, "{expected}");
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            assert_eq!(
                node(&prelude, &artifact, level),
                expected,
                "{level} ssa={ssa}"
            );
        }
    }
}

/// A type parameter whose bound has it inside a record: what its conversion needs is
/// found, and the compiler ends. dart2js 3.6.2 does not compile this program.
#[test]
#[ignore = "requires Node on PATH"]
fn a_bound_with_its_own_type_parameter_ends() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let source = programs.join("bound_of_itself.dart");
    let prelude = programs.join("foreign_lists.cjs");
    let directory = Scratch::new("JS353-bound");
    for level in ["-O1", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            let answer = node(&prelude, &artifact, level);
            assert_eq!(answer, "null\n2\nnull\n", "{level} ssa={ssa}");
        }
    }
}

/// An object of another window, or of a class that is no global, has the members of Dart
/// at its first use, and a list of the browser is read directly, with each operand
/// evaluated once. Nothing is put in `window`.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn an_object_of_the_browser_has_its_class_at_its_use() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let source = programs.join("foreign_page.dart");
    let prelude = programs.join("foreign_page.cjs");
    let directory = Scratch::new("JS240");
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
    assert!(expected.contains("canvas: 5\n"), "{expected}");
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            let what = format!("{level} ssa={ssa}");
            let answer = node(&prelude, &artifact, &what);
            // The loop of the SSA is the iterator of `ListMixin`, which notices a change
            // of the length in another place.
            let same = |l: &&str| {
                !(level == "-O4" && l.starts_with("range ")
                    || ssa == "1" && l.starts_with("changed "))
            };
            let answer: Vec<&str> = answer.lines().filter(same).collect();
            let expected: Vec<&str> = expected.lines().filter(same).collect();
            assert_eq!(answer, expected, "{what}");
            let text = std::fs::read_to_string(&artifact).unwrap();
            assert!(!text.contains("webkitSpeechRecognitionError"), "{what}");
            // The forms are really there (-O1 is not minified).
            if (level, ssa) == ("-O1", "0") {
                for form in [
                    "childNodes)), t$",
                    "childNodes)).length",
                    "] : null) ?? ",
                    ".getAttribute(\"a\")",
                    " ?? dart.adoptRead(",
                ] {
                    assert!(text.contains(form), "{what} lacks {form:?}");
                }
                // The length is read or compared at each step only where the body may
                // write, and only there is an index of the counter compared with it.
                let between = |from: &str, to: &str| {
                    let (_, rest) = text.split_once(from).unwrap();
                    rest.split_once(to).unwrap().0
                };
                let compares = "throwConcurrentModificationError";
                let (reads, writes) = (between("only reads", "a name hidden"), "\"writes\"");
                assert!(!reads.contains(compares), "{what}");
                assert!(!reads.contains(" ?? "), "{what}: {reads}");
                let each_step = |text: &str| {
                    let mut loops = text.lines().filter(|l| l.contains("for ("));
                    loops.any(|l| l.split(';').nth(1).is_some_and(|c| c.contains(".length")))
                };
                assert!(!each_step(reads), "{what}: {reads}");
                let hidden = between("a name hidden", writes);
                assert!(each_step(hidden), "{what}: {hidden}");
                assert!(
                    between(writes, "index with an effect").contains(compares),
                    "{what}"
                );
            }
        }
    }
}

/// What an object is when its properties, its tag or its prototype lie.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn an_object_of_javascript_is_what_the_engine_says() {
    let programs = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let source = programs.join("host_objects.dart");
    let prelude = programs.join("host_objects.cjs");
    let expected = std::fs::read_to_string(programs.join("host_objects.txt"))
        .unwrap()
        .replace("\r\n", "\n");
    let directory = Scratch::new("JS190-objects");
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        for ssa in ["0", "1"] {
            let artifact = directory.0.join(format!("ours{level}{ssa}.js"));
            compile(&source, &artifact, level, ssa);
            assert_eq!(
                node(&prelude, &artifact, level),
                expected,
                "{level} ssa={ssa}"
            );
        }
    }
}

/// Two answers that are not the ones of dart2js, on purpose. A `Proxy` of bytes
/// is no list: in dart2js it is one only after the program used other bytes,
/// and its `length` then throws. Bytes of another realm whose prototype is
/// frozen are a list: in dart2js every use of them throws.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn bytes_that_dart2js_answers_otherwise() {
    let directory = Scratch::new("JS190-bytes");
    let prelude = directory.0.join("prelude.cjs");
    let source = directory.0.join("main.dart");
    std::fs::write(
        &prelude,
        r#"globalThis.self = globalThis;
const vm = require('node:vm');
const frame = vm.createContext({});
globalThis.other = source => vm.runInContext(source, frame);
"#,
    )
    .unwrap();
    std::fs::write(
        &source,
        r#"import 'dart:js_interop';
import 'dart:typed_data';

@JS('eval')
external JSAny evaluate(String source);
@JS()
external JSAny other(String source);

void main() {
  print(evaluate('new Uint8Array([1, 2])') is List);
  final Object wrapped = evaluate('new Proxy(new Uint8Array([1, 2]), {})');
  print('${wrapped is List} ${wrapped is Uint8List} ${wrapped == wrapped}');
  final Object frozen = other(
      'Object.freeze(Uint8Array.prototype); new Uint8Array([3, 4])');
  print('${frozen is Uint8List} $frozen ${(frozen as List<int>)[1]} ${{frozen}.contains(frozen)}');
}
"#,
    )
    .unwrap();
    for level in ["-O1", "-O4"] {
        let artifact = directory.0.join(format!("ours{level}.js"));
        compile(&source, &artifact, level, "1");
        assert_eq!(
            node(&prelude, &artifact, level),
            "true\nfalse false true\ntrue [3, 4] 4 true\n",
            "{level}"
        );
    }
}

/// A program with the DOM alone pays for a `Proxy` only if it reads a member
/// whose value the scripts of the page choose, and then a `Proxy` is right.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn dom_programs_pay_for_proxies_only_where_they_can_come() {
    let directory = Scratch::new("JS190-dom");
    let prelude = directory.0.join("prelude.cjs");
    std::fs::write(
        &prelude,
        r#"globalThis.self = globalThis;
class Window extends EventTarget { get [Symbol.toStringTag]() { return 'Window'; } }
globalThis.Window = Window;
globalThis.window = new Window();
Window.prototype.fetch = async () => new Proxy({}, {get: () => 1});
setTimeout(() => window.dispatchEvent(new CustomEvent('made', {
  detail: new Proxy(new (class Mine {})(), {get: () => 1}),
})));
"#,
    )
    .unwrap();
    for (name, body, with, expected) in [
        ("target", "print(e.target == window);", false, "true\n"),
        (
            "collections",
            "if (e.type == '') print(document.querySelectorAll('a').length); print(1);",
            false,
            "1\n",
        ),
        (
            "detail",
            "final Object o = (e as CustomEvent).detail as Object; print(o is List); print(o is Map); print(o == o);",
            true,
            "false\nfalse\ntrue\n",
        ),
        (
            "promise",
            "window.fetch('/x').then((v) => print(v == v));",
            true,
            "true\n",
        ),
    ] {
        let source = directory.0.join(format!("{name}.dart"));
        let program = format!(
            "import 'dart:html'; void main() {{ window.on['made'].listen((e) {{ {body} }}); }}\n"
        );
        std::fs::write(&source, program).unwrap();
        for level in ["-O1", "-O4"] {
            let artifact = directory.0.join(format!("{name}{level}.js"));
            compile(&source, &artifact, level, "1");
            let text = std::fs::read_to_string(&artifact).unwrap();
            // `_hostClass`, as the emitter and as the minifier write it. The lookup by tag
            // has the name too, in another place.
            let asks = (["\"BYTES_PER_ELEMENT\" in ", "`BYTES_PER_ELEMENT`in "].iter())
                .any(|mark| text.contains(mark));
            assert_eq!(asks, with, "{name} {level}");
            assert_eq!(node(&prelude, &artifact, level), expected, "{name} {level}");
        }
    }
}
