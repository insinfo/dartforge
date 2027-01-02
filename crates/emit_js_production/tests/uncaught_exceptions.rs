//! An error that the program does not catch, synchronous or asynchronous, ends
//! it as in dart2js: the file installs no handler, and Node writes the text of
//! the error with its stack trace, once, and exits with 1.
//! The asynchronous ones reach the host as errors, and not as rejected
//! promises, and the microtasks after them run.

use std::process::Command;

#[test]
#[ignore = "requires the Dart SDK sources and Node on PATH"]
fn uncaught_exceptions_reach_the_host() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-uncaught-exceptions-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    for (name, declaration, wait) in [
        ("sync", "void main()", ""),
        (
            "async",
            "Future<void> main() async",
            "await Future<void>.value();",
        ),
    ] {
        let source = directory.join(format!("{name}.dart"));
        std::fs::write(
            &source,
            format!(
                "class HostNames {{
  int exit() => 1;
  int on() => 2;
  int stderr() => 3;
  int write() => 4;
}}
{declaration} {{
  final names = HostNames();
  print([names.exit(), names.on(), names.stderr(), names.write()]);
  {wait}
  throw 'production failure';
}}
"
            ),
        )
        .unwrap();
        for level in ["-O1", "-O2", "-O3", "-O4"] {
            let artifact = directory.join(format!("{name}{level}.js"));
            let compile = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
                .arg(&source)
                .arg("-o")
                .arg(&artifact)
                .arg(level)
                .output()
                .unwrap();
            assert!(
                compile.status.success(),
                "{name} {level}: {}",
                String::from_utf8_lossy(&compile.stderr)
            );
            let run = Command::new("node").arg(&artifact).output().unwrap();
            let stderr = String::from_utf8_lossy(&run.stderr).replace("\r\n", "\n");
            assert_eq!(run.status.code(), Some(1), "{name} {level}: {stderr}");
            assert_eq!(
                String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
                "[1, 2, 3, 4]\n",
                "{name} {level}"
            );
            assert_eq!(
                stderr.matches("production failure\n    at ").count(),
                1,
                "{name} {level}: {stderr}"
            );
            assert!(!stderr.contains("Unhandled"), "{name} {level}: {stderr}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// The handlers of the host, before the program: what comes as an error, as
/// `window.onerror` gets it, and what comes as a rejected promise.
const HANDLERS: &str = "process.on('uncaughtException', (e, origin) => console.log(origin + ': ' + e.message.split('\\n')[0]));
process.on('unhandledRejection', (e) => console.log('rejection: ' + e.message.split('\\n')[0]));
";

/// The same of a page, which has `reportError`.
const PAGE: &str = "globalThis.reportError = (e) => console.log('uncaughtException: ' + e.message.split('\\n')[0]);
";

/// A page that takes `reportError` away after the first error.
const TAKEN: &str = "globalThis.reportError = (e) => { delete globalThis.reportError; console.log('uncaughtException: ' + e.message.split('\\n')[0]); };
";

/// A page that gets `reportError` only after the first error.
const GIVEN: &str = "process.once('uncaughtException', () => { globalThis.reportError = (e) => console.log('reported: ' + e.message); });
";

const ASYNCHRONOUS: &str = "import 'dart:async';

Future<void> late(String text) async {
  await null;
  throw text;
}

void main() {
  scheduleMicrotask(() => throw 'microtask');
  scheduleMicrotask(() => print('the next microtask'));
  late('body');
  Future<void>.error(StateError('future'));
  Future<int>(() => 1).then((_) => throw ArgumentError('then'));
  Completer<void>().completeError('completer');
  Stream<int>.error('stream').listen(print);
  Timer(Duration.zero, () => throw 'timer');
  runZonedGuarded(() {
    scheduleMicrotask(() => throw 'zone');
  }, (error, _) => print('caught: $error'));
  Timer(const Duration(milliseconds: 20), () => print('end'));
}
";

/// The lines of the page compiled by dart2js, in this order.
const EXPECTED: &str = "uncaughtException: microtask
the next microtask
uncaughtException: body
uncaughtException: Bad state: future
uncaughtException: completer
uncaughtException: stream
caught: zone
uncaughtException: Invalid argument(s): then
uncaughtException: timer
end
";

#[test]
#[ignore = "requires the Dart SDK sources and Node on PATH"]
fn asynchronous_errors_are_no_rejected_promises() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-asynchronous-errors-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("asynchronous.dart");
    std::fs::write(&source, ASYNCHRONOUS).unwrap();
    std::fs::write(directory.join("handlers.cjs"), HANDLERS).unwrap();
    for (name, page) in [("page", PAGE), ("taken", TAKEN), ("given", GIVEN)] {
        let file = directory.join(format!("{name}.cjs"));
        std::fs::write(file, format!("{HANDLERS}{page}")).unwrap();
    }
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        let compile = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(directory.join("out.js"))
            .arg(level)
            .output()
            .unwrap();
        assert!(
            compile.status.success(),
            "{level}: {}",
            String::from_utf8_lossy(&compile.stderr)
        );
        for handlers in ["handlers", "page", "taken", "given"] {
            let run = Command::new("node")
                .args(["-r", &format!("./{handlers}.cjs"), "out.js"])
                .current_dir(&directory)
                .output()
                .unwrap();
            assert_eq!(
                String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"),
                EXPECTED,
                "{level} {handlers}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

const TRACES: &str = "import 'dart:async';

void main() {
  Timer.run(() => throw 'plain');
  Future<void>.error(StateError('no trace'), StackTrace.empty);
  Future<void>.error(StateError('a trace'), StackTrace.fromString('the trace'));
  Completer<void>().completeError('completer', StackTrace.fromString('two\\nlines'));
  Timer.run(() => Error.throwWithStackTrace('thrown', StackTrace.fromString('of the throw')));
  Timer.run(() {
    try {
      Error.throwWithStackTrace('caught', StackTrace.fromString('the same'));
    } catch (e, s) {
      print('$e: $s');
    }
  });
  Timer.run(() {
    try {
      throw StateError('again');
    } catch (e, s) {
      Error.throwWithStackTrace(ArgumentError('another object'), s);
    }
  });
  () async {
    try {
      await Future<void>.error('in a body', StackTrace.fromString('of the future'));
    } catch (e, s) {
      print('$e: $s');
      rethrow;
    }
  }();
}
";

/// `message`, the first line of `stack` and whether it has frames, as in dart2js.
const TRACE_LINES: &str = r#"["Bad state: no trace","",false]
["Bad state: a trace","the trace",false]
["completer","two\nlines",false]
["in a body","of the future",false]
["plain","plain",true]
["thrown","of the throw",false]
["Invalid argument(s): another object","Bad state: again",true]
caught: the same
in a body: of the future
"#;

#[test]
#[ignore = "requires the Dart SDK sources and Node on PATH"]
fn the_trace_of_an_uncaught_error_is_its_stack() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-trace-in-stack-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("traces.dart");
    std::fs::write(&source, TRACES).unwrap();
    std::fs::write(
        directory.join("handler.cjs"),
        "process.on('uncaughtException', (e) => console.log(JSON.stringify(
  [e.message, e.stack.split('\\n    at ')[0], e.stack.includes('\\n    at ')])));\n",
    )
    .unwrap();
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        let compile = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(directory.join("out.js"))
            .arg(level)
            .output()
            .unwrap();
        assert!(
            compile.status.success(),
            "{level}: {}",
            String::from_utf8_lossy(&compile.stderr)
        );
        let run = Command::new("node")
            .args(["-r", "./handler.cjs", "out.js"])
            .current_dir(&directory)
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n");
        // The turns of the events of dart2js in Node have another order.
        let sorted = |text: &str| {
            let mut lines: Vec<String> = text.lines().map(String::from).collect();
            lines.sort();
            lines
        };
        assert_eq!(
            sorted(&text),
            sorted(TRACE_LINES),
            "{level}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// The constructor of each error that a page gets is `Error`: monitors group
/// errors by its name, and the one of the class of the runtime is minified.
#[test]
#[ignore = "requires the Dart SDK sources and Node on PATH"]
fn uncaught_exceptions_have_the_constructor_error() {
    let name = format!("dartforge-uncaught-constructor-{}", std::process::id());
    let directory = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("main.dart");
    let text = "import 'dart:async';
void main() {
  scheduleMicrotask(() => throw StateError('state'));
  Future<void>.error('given', StackTrace.fromString('the trace'));
  throw 'sync';
}
";
    std::fs::write(&source, text).unwrap();
    let handlers = directory.join("handlers.cjs");
    let text = "globalThis.self = globalThis;
process.on('uncaughtException', (e) =>
    console.log(e.constructor === Error, e instanceof Error,
        Reflect.set(e, 'constructor', Error), e.message));
";
    std::fs::write(&handlers, text).unwrap();
    for level in ["-O1", "-O2", "-O4"] {
        let artifact = directory.join(format!("main{level}.js"));
        let mut compiler = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"));
        let output = compiler.arg(&source).arg("-o").arg(&artifact).arg(level);
        let output = output.output().unwrap();
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{level}: {stderr}");
        let mut node = Command::new("node");
        let output = node.arg("-r").arg(&handlers).arg(&artifact).output();
        assert_eq!(
            String::from_utf8_lossy(&output.unwrap().stdout).replace("\r\n", "\n"),
            "true true true sync\ntrue true true Bad state: state\ntrue true true given\n",
            "{level}"
        );
    }
    std::fs::remove_dir_all(&directory).unwrap();
}
