//! An `await` gives the error of its future to the body of the `async`
//! function without a new JavaScript `Error`, whose stack trace, captured when
//! it is made, costs more than everything else. dart2js makes one only for an
//! `Error` of Dart that has no trace yet.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Counts the errors that are made and have a stack trace to capture.
const COUNTER: &str = "globalThis.self = globalThis;\nlet made = 0;\n\
globalThis.Error = new Proxy(Error, {construct(target, list, derived) {\n  \
made++;\n  return Reflect.construct(target, list, derived);\n}});\n\
globalThis.made = () => made;\n";

const SOURCE: &str = "import 'dart:async';
import 'dart:js_interop';

@JS('made')
external int made();

final given = StackTrace.fromString('given');
int caught = 0;

Future<void> pass(Future<void> Function() f) async {
  await f();
}

Future<void> again(Future<void> Function() f) async {
  try {
    await f();
  } catch (e) {
    rethrow;
  }
}

Stream<int> values(Future<void> Function() f) async* {
  await f();
}

Future<void> count(String name, Future<void> Function() f) async {
  final before = made();
  for (var i = 0; i < 10; i++) {
    try {
      await f();
    } catch (e, st) {
      if (identical(st, given)) caught++;
    }
  }
  print('$name ${made() - before} $caught');
}

Future<void> main() async {
  Future<void> exception() => Future<void>.error('text', given);
  Future<void> error() => Future<void>.error(StateError('state'), given);
  await count('exception', exception);
  await count('error', error);
  await count('pass', () => pass(error));
  await count('rethrow', () => again(exception));
  await count('stream', () => values(error).drain<void>());
  await count('throw', () async => throw 'thrown');
}
";

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn compiled(source: &Path, artifact: &Path, level: &str, ssa: &str, callbacks: &str) {
    let output = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .args([source, Path::new("-o"), artifact])
        .args([level, "--no-minify"])
        .env("DARTFORGE_JSPROD_SSA", ssa)
        .env("DARTFORGE_JSPROD_AWAIT_CALLBACKS", callbacks)
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{level} {ssa}: {stderr}");
}

/// What the program writes, with a prelude that runs before it.
fn run(prelude: &Path, artifact: &Path) -> String {
    let mut node = Command::new("node");
    let output = node.arg("-r").arg(prelude).arg(artifact).output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{}: {stderr}", artifact.display());
    String::from_utf8_lossy(&output.stdout).replace("\r\n", "\n")
}

const LEVELS: [(&str, &str); 4] = [("-O1", "1"), ("-O2", "0"), ("-O2", "1"), ("-O4", "1")];

#[test]
#[ignore = "requires the Dart SDK sources and Node on PATH"]
fn an_awaited_error_makes_no_javascript_error() {
    let name = format!("dartforge-awaited-errors-{}", std::process::id());
    let directory = Scratch(std::env::temp_dir().join(name));
    let directory: &Path = &directory.0;
    std::fs::create_dir_all(directory).unwrap();
    let source = directory.join("main.dart");
    std::fs::write(&source, SOURCE).unwrap();
    let counter = directory.join("counter.cjs");
    std::fs::write(&counter, COUNTER).unwrap();
    // The patch of the callbacks of an `await` rewrites the line that the one
    // of its error changes, which a skipped patch would leave as it was.
    for callbacks in ["1", "0"] {
        for (level, ssa) in LEVELS {
            let artifact = directory.join(format!("main{level}-{ssa}-{callbacks}.js"));
            compiled(&source, &artifact, level, ssa, callbacks);
            assert_eq!(
                run(&counter, &artifact),
                "exception 0 10\nerror 0 20\npass 0 30\nrethrow 0 40\nstream 0 50\nthrow 10 50\n",
                "{level} {ssa} {callbacks}"
            );
        }
    }
}

/// The traces that `catch`, `catchError`, zones and `Error.stackTrace` give
/// after 0, 1, 2 and 5 `async` functions, the errors that leave through a
/// promise and come back, and the ones that JavaScript made, as in dart2js.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn traces_and_interop_are_those_of_dart2js() {
    let name = format!("dartforge-awaited-traces-{}", std::process::id());
    let directory = Scratch(std::env::temp_dir().join(name));
    let directory: &Path = &directory.0;
    std::fs::create_dir_all(directory).unwrap();
    let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/awaited_errors.dart");
    let prelude = directory.join("prelude.cjs");
    std::fs::write(&prelude, "globalThis.self = globalThis;\n").unwrap();
    let reference = directory.join("reference.js");
    let output = Command::new("dart")
        .args(["compile", "js", "-O2", "--no-minify", "--no-source-maps"])
        .args([source.as_path(), Path::new("-o"), &reference])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "dart2js: {text}");
    let expected = run(&prelude, &reference);
    assert_eq!(expected.lines().count(), 884);
    for (level, ssa) in LEVELS {
        let artifact = directory.join(format!("traces{level}-{ssa}.js"));
        compiled(&source, &artifact, level, ssa, "1");
        let found = run(&prelude, &artifact);
        for (found, expected) in found.lines().zip(expected.lines()) {
            assert_eq!(found, expected, "{level} {ssa}");
        }
        assert_eq!(found, expected, "{level} {ssa}");
    }
}
