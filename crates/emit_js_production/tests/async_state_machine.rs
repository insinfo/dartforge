//! `async` bodies as state machines (`emit_js/src/async_machine.rs`,
//! `docs/JS-PRODUCAO-VELOCIDADE.md` §9): every control structure around an
//! `await`, the evaluation order around it, errors, `finally` and the order
//! of the event loop give the VM's output at each level, with the lowering
//! and without it (the generator). The bodies of `sync*` are the same machine.

use std::path::{Path, PathBuf};
use std::process::Command;

/// An empty directory of the test `name`, which removes it.
fn new_directory(name: &str) -> PathBuf {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-async_state_machine-{name}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    directory
}

#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn async_state_machine_matches_the_vm() {
    matches_the_vm("async_state_machine");
}

/// The zone refuses what delivers the result: the error goes to the caller.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn errors_of_an_async_end_go_to_the_caller() {
    matches_the_vm("errors_of_an_async_end");
}

/// Each call gives the end of the stack to the one above, and the program ends.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn the_end_of_the_stack_in_an_async_function_goes_to_the_caller() {
    matches_the_vm("overflow_of_an_async_function");
}

/// A `null` that the function cannot give ends it with an error, also where the value is
/// not checked at the `return`.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_null_that_an_async_function_cannot_give_is_its_error() {
    matches_the_vm("null_from_an_async_function");
}

fn matches_the_vm(program: &str) {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(format!("../emit_js/tests/programs/{program}.dart"));
    let awaits = std::fs::read_to_string(&source).unwrap().contains("await ");
    let vm = Command::new("dart")
        .arg("run")
        .arg(&source)
        .output()
        .unwrap();
    assert!(
        vm.status.success(),
        "{}",
        String::from_utf8_lossy(&vm.stderr)
    );
    let expected = String::from_utf8(vm.stdout).unwrap().replace("\r\n", "\n");
    let directory = new_directory(program);
    // The last has the generator also in the functions without `await`.
    for (level, switch, without_await) in [
        ("-O1", "1", "1"),
        ("-O2", "1", "1"),
        ("-O3", "1", "1"),
        ("-O4", "1", "1"),
        ("-O1", "0", "1"),
        ("-O4", "0", "1"),
        ("-O1", "0", "0"),
    ] {
        let artifact = directory.join(format!("out{level}{switch}{without_await}.js"));
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .arg(level)
            .env("DARTFORGE_JSPROD_ASYNC_MACHINE", switch)
            .env("DARTFORGE_JSPROD_SYNC_ASYNC_BODIES", without_await)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        if level == "-O1" {
            // Not minified: the state machines are visible.
            let js = std::fs::read_to_string(&artifact).unwrap();
            let machines = switch == "1" && awaits;
            assert_eq!(js.contains("switch (t$goto)"), machines);
        }
        let run = Command::new("node")
            .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
            .arg(&artifact)
            .output()
            .unwrap();
        assert!(
            run.status.success() && run.stderr.is_empty(),
            "{level} switch={switch}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
            expected,
            "{level} switch={switch}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// A future written by the program whose `then` runs the function to its end and
/// then throws (JS116): the result of the function stays, and the error goes to the
/// zone.
const LATE: &str = r#"
import 'dart:async';

class Late implements Future<int> {
  Future<R> then<R>(FutureOr<R> Function(int) onValue, {Function? onError}) {
    onValue(1);
    throw 'late';
  }

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<int> value() async => await Late();

Future<int> error() async {
  await Late();
  throw 'own';
}

Future<void> main() async {
  for (final (name, f) in [('value', value), ('error', error)]) {
    print(name);
    runZonedGuarded(() {
      f().then((v) => print('  value $v'), onError: (Object e) => print('  error $e'));
    }, (e, s) => print('  zone $e'));
    await Future<void>.delayed(const Duration(milliseconds: 5));
  }
}
"#;

#[test]
#[ignore = "requires Node on PATH"]
fn an_error_of_then_after_the_end_goes_to_the_zone() {
    let directory = std::env::temp_dir().join(format!(
        "dartforge-late-error-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(&directory).unwrap();
    let source = directory.join("late.dart");
    std::fs::write(&source, LATE).unwrap();
    for options in [&["-O1"][..], &["-O1", "--enable-asserts"], &["-O3"]] {
        let artifact = directory.join("out.js");
        let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
            .arg(&source)
            .arg("-o")
            .arg(&artifact)
            .args(options)
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        let run = Command::new("node")
            .args(["-e", "globalThis.self=globalThis;require(process.argv[1])"])
            .arg(&artifact)
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
            "value\n  value 1\n  zone late\nerror\n  error own\n  zone late\n",
            "{options:?}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// The JavaScript of `source` at `level`, and what it prints after `before` runs.
fn run_production(directory: &Path, source: &str, level: &str, before: &str) -> (String, String) {
    let entry = directory.join("main.dart");
    let artifact = directory.join(format!("main{level}.js"));
    std::fs::write(&entry, source).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_dartforge-jsprod"))
        .arg(&entry)
        .arg("-o")
        .arg(&artifact)
        .arg(level)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let script = format!("globalThis.self=globalThis;{before};require(process.argv[1])");
    let run = Command::new("node")
        .args(["-e", &script])
        .arg(&artifact)
        .output()
        .unwrap();
    assert!(
        run.status.success() && run.stderr.is_empty(),
        "{level}: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    (
        std::fs::read_to_string(&artifact).unwrap(),
        String::from_utf8(run.stdout).unwrap().replace("\r\n", "\n"),
    )
}

/// A body that steps its own iterator: the step is over when the value is
/// evaluated, as in dart2js, and the inner one goes on from the next state. The
/// iterable of a `yield*` is evaluated before the step ends, there and here.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_sync_star_body_may_step_its_own_iterator() {
    let directory = new_directory("own");
    let source = "late Iterator<int> it;\n\
int probe() {\n  print(it.moveNext());\n  return 1;\n}\n\
Iterable<int> values() sync* {\n  yield probe();\n  yield 2;\n}\n\
var depth = 0;\n\
Iterable<int> many() {\n  if (depth++ == 0) print('${it.moveNext()} ${it.current}');\n  return [10, 20];\n}\n\
Iterable<int> delegates() sync* {\n  yield* many();\n  yield 2;\n}\n\
void main() {\n  it = values().iterator;\n  print(it.moveNext());\n  print(it.current);\n  print(it.moveNext());\n\
  it = delegates().iterator;\n  while (it.moveNext()) {\n    print(it.current);\n  }\n}\n";
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        let (js, printed) = run_production(&directory, source, level, "");
        assert_eq!(
            printed, "true\ntrue\n1\nfalse\ntrue 10\n10\n20\n2\n",
            "{level}"
        );
        if level == "-O1" {
            // No type is made for the iterable nor for the iterator.
            assert!(js.contains("return new async._SyncStarIterable.new("));
            assert!(js.contains("new async._SyncStarIterator.new(this[$P_async__elementType], "));
            // The one that a type test makes is kept.
            assert_eq!(
                js.matches("return t === void 0 ? this[$P_async__ownType] = ")
                    .count(),
                2
            );
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// A loop that computes keeps its variables to itself: entered again in the middle
/// of it, the body would read old values. It throws, as a generator does.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_step_that_computes_is_not_entered_again() {
    let directory = new_directory("again");
    let source = "late Iterator<int> it;\nvar tried = false;\n\
void probe(int i) {\n  if (i != 2 || tried) return;\n  tried = true;\n  try {\n    print('inner ${it.moveNext()}');\n  } catch (_) {\n    print('refused');\n  }\n}\n\
Iterable<int> counted(int n) sync* {\n  var total = 0;\n  for (var i = 0; i < n; i++) {\n    total += i;\n    probe(i);\n    if (i.isOdd) yield total;\n    total += 100;\n  }\n}\n\
void main() {\n  it = counted(6).iterator;\n  while (it.moveNext()) {\n    print(it.current);\n  }\n\
  print(counted(6).toList());\n}\n";
    for level in ["-O1", "-O4"] {
        let (js, printed) = run_production(&directory, source, level, "");
        assert_eq!(printed, "101\nrefused\n306\n[101, 306, 515]\n", "{level}");
        if level == "-O1" {
            assert!(js.contains("t$busy = true;"));
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// The value of a `yield` outside such a loop may step the iterator: the state is
/// the next one and every variable is shared. dart2js -O4 prints the same for the
/// first two bodies, and every level for the last. The third steps itself in a loop
/// that computes. In the last one the getter `iterator` of a `yield*` inside such a
/// loop does it, and then throws: the handler reads what the inner step wrote.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_value_may_step_its_own_iterator() {
    let directory = new_directory("value");
    let source = r#"late Iterator<int> it;
int probe(bool fails) {
  if (it.moveNext()) print('inner ${it.current}');
  if (fails) throw 'failure';
  return 0;
}
Iterable<int> values(bool fails) sync* {
  var n = 0;
  while (n < 1) {
    n++;
  }
  try {
    yield probe(fails) + n;
    n += 10;
    yield n;
  } catch (_) {
    yield -n;
  }
}
// The parameter has the name of a class of JavaScript, which the refusal uses.
Iterable<int> named(int TypeError) sync* {
  var n = TypeError;
  while (n > 0) {
    n--;
    if (n == 1) {
      try {
        print(it.moveNext());
      } catch (_) {
        print('refused');
      }
    }
  }
  yield n;
}
class Stepping extends Iterable<int> {
  Iterator<int> get iterator {
    probe(true);
    return <int>[].iterator;
  }
}
bool third(int n) => n % 3 == 0;
Iterable<int> delegated(Iterable<int> stepping) sync* {
  var n = 0;
  try {
    while (n < 8) {
      n++;
      if (n == 3) yield* stepping;
      if (n > 3 && third(n)) yield n;
    }
  } catch (_) {
    yield -n;
  }
  yield n;
}
void main() {
  for (final body in [values(false), values(true), named(3), delegated(Stepping())]) {
    it = body.iterator;
    while (it.moveNext()) {
      print(it.current);
    }
  }
}
"#;
    for level in ["-O1", "-O4"] {
        let (_, printed) = run_production(&directory, source, level, "");
        assert_eq!(
            printed, "inner 11\n11\ninner 11\n-11\nrefused\n0\ninner 6\n-6\n6\n",
            "{level}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// `current` where there is none is checked by the levels that check implicit
/// casts, as in dart2js.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn the_current_of_a_sync_star_outside_its_elements() {
    let directory = new_directory("current");
    let source = r#"Iterable<int> one() sync* {
  yield 1;
}
Iterable<int?> two() sync* {
  yield null;
  yield 2;
}
void main() {
  final it = one().iterator;
  for (var more = true; more;) {
    try {
      final Object? now = it.current;
      print('value $now');
    } on TypeError {
      print('no value');
    }
    more = it.moveNext();
  }
  try {
    final Object? now = it.current;
    print('value $now');
  } on TypeError {
    print('no value');
  }
  final pair = two().iterator;
  print(pair.current);
  while (pair.moveNext()) {
    print(pair.current);
  }
}
"#;
    for (level, none) in [
        ("-O1", "no value"),
        ("-O2", "no value"),
        ("-O3", "value null"),
        ("-O4", "value null"),
    ] {
        let (_, printed) = run_production(&directory, source, level, "");
        assert_eq!(
            printed,
            format!("{none}\nvalue 1\n{none}\nnull\nnull\n2\n"),
            "{level}"
        );
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// `_yieldStar` trusts its parameter: a `dynamic` operand of a `yield*` is
/// converted before, wherever it comes from.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn the_dynamic_operand_of_a_yield_star_is_checked() {
    let directory = new_directory("operand");
    let source = "class Box<T> {\n  T value;\n  Box(this.value);\n  dynamic get getter => value;\n}\n\
dynamic same(dynamic x) => x;\n\
Iterable<int> variable(dynamic d) sync* {\n  yield* d;\n}\n\
Iterable<int> call(dynamic d) sync* {\n  yield* same(d);\n}\n\
Iterable<int> field(dynamic d) sync* {\n  yield* Box<dynamic>(d).value;\n}\n\
Iterable<int> getter(dynamic d) sync* {\n  yield* Box<dynamic>(d).getter;\n}\n\
Iterable<int> either(dynamic d) sync* {\n  yield* d is String ? <int>[] : d;\n}\n\
Iterable<int> cases(dynamic d) sync* {\n  yield* switch (d) { String() => <int>[], _ => d };\n}\n\
Iterable<T> generic<T>(dynamic d) sync* {\n  yield* d;\n}\n\
dynamic untyped(dynamic d) sync* {\n  yield* d;\n}\n\
Object object(dynamic d) sync* {\n  yield* same(d);\n}\n\
bare(dynamic d) sync* {\n  try {\n    yield* d;\n  } on TypeError {\n    yield 'no';\n  }\n}\n\
Iterable<dynamic> loose() sync* {\n  yield 1;\n}\n\
Iterable<int> tight() sync* {\n  yield 1;\n}\n\
void main() {\n  for (final f in [variable, call, field, getter, either, cases, generic<int>]) {\n\
    final seen = <Object?>[];\n    for (final Object? d in [tight(), [1], loose(), <dynamic>[1], 1, null]) {\n\
      try {\n        seen.addAll(f(d));\n      } on TypeError {\n        seen.add('no');\n      }\n    }\n    print(seen);\n  }\n\
  for (final dynamic f in [untyped, object, bare]) {\n\
    final seen = <Object?>[];\n    for (final Object? d in [tight(), [1], loose(), <dynamic>[1], 1, null]) {\n\
      try {\n        seen.addAll(f(d) as Iterable<dynamic>);\n      } on TypeError {\n        seen.add('no');\n      }\n    }\n    print(seen);\n  }\n}\n";
    for level in ["-O1", "-O2"] {
        let (_, printed) = run_production(&directory, source, level, "");
        let expected = "[1, 1, no, no, no, no]\n".repeat(7) + &"[1, 1, 1, 1, no, no]\n".repeat(3);
        assert_eq!(printed, expected, "{level}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// An error under a `yield*` keeps the stack that the program gave it, from each
/// place of the nested iterator that may throw (JS301). Not in `corpus/js`: the
/// runtime of dartdevc, which development uses, loses it (UP174).
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn an_error_under_a_yield_star_keeps_its_stack() {
    let directory = new_directory("stack");
    let source = r#"Never fail(String place) =>
    Error.throwWithStackTrace('failure', StackTrace.fromString('from $place'));

class Failing extends Iterable<int> implements Iterator<int> {
  final String place;
  int steps = 0;
  Failing(this.place);

  Iterator<int> get iterator => place == 'iterator' ? fail(place) : this;
  bool moveNext() => place == 'moveNext' && steps == 1 ? fail(place) : steps++ < 2;
  int get current => place == 'current' ? fail(place) : steps;
}

Iterable<int> outer(Iterable<int> inner) sync* {
  yield 1;
  yield* inner;
}

Iterable<int> deep(Iterable<int> inner) sync* {
  yield* outer(inner);
}

Iterable<int> failing() sync* {
  yield 1;
  fail('body');
}

void main() {
  for (final inner in [
    Failing('moveNext'),
    Failing('current'),
    Failing('iterator'),
    failing(),
    outer(Failing('current')),
  ]) {
    for (final make in [outer, deep]) {
      final it = make(inner).iterator;
      var values = 0;
      try {
        while (it.moveNext()) values += it.current;
      } catch (e, s) {
        print('$values $e $s ${it.moveNext()}');
      }
    }
  }
}
"#;
    let expected = "\
2 failure from moveNext false\n\
1 failure from moveNext false\n\
1 failure from current false\n\
1 failure from current false\n\
1 failure from iterator false\n\
1 failure from iterator false\n\
2 failure from body false\n\
2 failure from body false\n\
2 failure from current false\n\
2 failure from current false\n\
";
    for level in ["-O1", "-O2", "-O3", "-O4"] {
        let (_, printed) = run_production(&directory, source, level, "");
        assert_eq!(printed, expected, "{level}");
    }
    std::fs::remove_dir_all(directory).unwrap();
}

/// A `finally` that throws leaves nothing behind: the stack of the states to go
/// to does not grow with the turns of the loop.
#[test]
#[ignore = "requires Dart 3.6.2 and Node on PATH"]
fn a_finally_that_throws_in_a_loop_leaves_no_state() {
    let directory = new_directory("finally");
    let source = "Future<int> later(int v) async => v;\n\
Future<int> waits(int n) async {\n  var sum = 0;\n  for (var i = 0; i < n; i++) {\n    try {\n      try {\n        sum += await later(1);\n      } finally {\n        await later(0);\n        throw i;\n      }\n    } catch (_) {}\n  }\n  return sum;\n}\n\
Iterable<int> values(int n) sync* {\n  for (var i = 0; i < n; i++) {\n    try {\n      try {\n        yield i;\n      } finally {\n        throw i;\n      }\n    } catch (_) {}\n  }\n}\n\
Future<void> main() async {\n  print(await waits(400));\n  print(values(400).last);\n}\n";
    // The stack gets one number at a time. So does the one of the reader of types, which
    // has a dozen entries; one entry for each turn would be 400.
    let before = "const push = Array.prototype.push; let most = 0;\
Array.prototype.push = function(...a) { const n = push.apply(this, a); \
if (a.length === 1 && typeof a[0] === 'number' && n > most) most = n; return n; };\
process.on('exit', () => console.log(most < 50 ? 'short' : 'long ' + most))";
    for level in ["-O1", "-O4"] {
        let (js, printed) = run_production(&directory, source, level, before);
        assert_eq!(printed, "400\n399\nshort\n", "{level}");
        if level == "-O1" {
            // Not minified: the steps of `values` are visible.
            assert!(js.contains("return t$it[_current] = i, 1;"), "{level}");
        }
    }
    std::fs::remove_dir_all(directory).unwrap();
}
