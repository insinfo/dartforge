// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// prod-follows-dart2js: DDC gives an error of JavaScript and a `String` object
// classes of Dart, and does not convert what JavaScript throws.
// Every kind of JavaScript value: its text, its type and what it is in Dart,
// and the Dart object that `catch` gives for what JavaScript throws.
import 'dart:async';
import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String source);

const values = [
  'new String("s")', 'new String("")', 'new Number(3)', 'new Number(-0)',
  'new Boolean(false)', //
  'Object(Symbol("s"))', 'Object(10n)', 'Symbol("s")', '10n', '"s"', '1.5',
  '-0', 'true',
  'new Date(NaN)', '(function named(a) { return a; })', '(class Foo {})',
  '/a/g', 'new Map()', //
  'Object.create(null)', '({a: 1})',
  'new (class Foo { toString() { return "foo"; } })()',
  'new Error("e")', 'new RangeError("r")', 'new TypeError("t")',
  'new SyntaxError("s")',
  'new (class Mine extends TypeError {})("m")',
  'new Proxy({}, {})', 'new Proxy(function() {}, {})',
  '({toString() { throw new Error("no text"); }})',
  '({toString() { return 5; }})',
  '({toString() { return null; }})', '({toString() { return {}; }})',
  '({toString: 5})',
  '({toString: null, valueOf() { return 7; }})',
  '({[Symbol.toPrimitive](h) { return "p " + h; }})',
  'Object.freeze({})', 'Object.freeze(new Error("frozen"))',
];

const throwers = [
  '((o) => o.x)(null)', '((o) => o.f())(null)', '((o) => o.x)(undefined)',
  '((o) => o.f())(undefined)', //
  '((o) => o.x = 1)(null)', '((o) => o.f())({})',
  '((o) => o.f(1, 2))({toString() { return "text"; }})',
  '((o) => o.a.b())({a: {}})', '((f) => f())(3)', 'new (3)()', 'notDeclared',
  'new Array(-1)',
  '(1.5).toFixed(200)', '1n + 1', '(function f() { f(); })()',
  'throw new TypeError("t")', 'throw new TypeError("")',
  'throw new RangeError("r")', 'throw new Error("e")',
  'throw "text"', 'throw 5', 'throw {}',
  'throw Object.freeze({})',
  'throw Object.freeze(new TypeError("frozen"))', 'throw Object.create(null)',
  'throw new String("s")',
  'throw new (class Mine extends RangeError {})("mine")',
];

String text(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    try {
      return 'throws $e';
    } catch (_) {
      return 'throws an error without a text';
    }
  }
}

String bits(List<bool> tests) => tests.map((b) => b ? '1' : '0').join();

String kinds(Object? v) => bits([
      v is String, v is num, v is int, v is double, v is bool, v is List,
      v is Function, v is Comparable, //
      v is Pattern, v is Error, v is Exception, v is TypeError,
      v is NoSuchMethodError, v is ArgumentError,
      v is RangeError, v is StackOverflowError,
    ]);

void show(Object v) {
  print(
      '  ${text(() => '$v')} | ${text(() => v.toString())} | ${text(() => (v as dynamic).toString())} | ${text(() => v.toString.call())}');
  print('  ${text(() => [
        v
      ])} | ${text(() => StringBuffer()..write(v))} | ${text(() => Error.safeToString(v))}');
  print(
      '  ${text(() => v.runtimeType)} | ${kinds(v)} | ${text(() => v as Uri)}');
  print('  ${text(() => bits([
            v == v,
            v == 's',
            v == 3,
            identical(v, v),
            v.hashCode == v.hashCode,
            {v}.contains(v),
            v.toString == v.toString
          ]))}');
}

String caught(Object? e) =>
    '${text(() => e)} | ${text(() => e.runtimeType)} | ${text(() => Error.safeToString(e))} | ${kinds(e)}';

void showAll() {
  for (final s in values) {
    print(s);
    show(evaluate(s)!);
  }
  for (final s in throwers) {
    print(s);
    try {
      try {
        evaluate(s);
      } catch (e, st) {
        print(
            '  ${caught(e)} ${'$st'.isNotEmpty} ${e is Error && e.stackTrace == null}');
        rethrow;
      }
    } on ArgumentError catch (e) {
      print('  an ArgumentError ${e.message}');
    } on TypeError {
      print('  a TypeError');
    } on NoSuchMethodError {
      print('  a NoSuchMethodError');
    } on Error {
      print('  an Error');
    } catch (e) {
      print('  another object');
    }
  }
}

/// Names with a line break, no text, the texts of the messages and a long one.
void names() {
  final parts = {
    r'\n': r'\n', r'\r': r'\r', r'\r\n': r'\r\n', r'\u2028': r'\u2028', //
    r'\u2029': r'\u2029', 'nothing': '', 'dot': '.', 'quote': r"\')",
    'end': ' is not a function', r'$&': r'$&', 'long': 'n' * 2000,
  };
  parts.forEach((title, part) {
    for (final s in [
      "((o) => o['a${part}b']())({})", "((o) => o['$part']())({})",
      "((o) => o['a${part}b'])(null)", "((o) => o['$part']())(undefined)",
      "((o) => o['a${part}b']())({'a${part}b': 5})",
      "((o) => o.x())({toString() { return 'r${part}s'; }})",
      "(() => { throw new TypeError('a${part}b'); })()",
      "(() => { throw new TypeError('$part'); })()",
      "(() => { throw new TypeError('o.a${part}b is not a function'); })()",
      "(() => { throw new TypeError('${part}x.y is not a function$part'); })()",
      "(() => { throw new RangeError('$part RangeError: a${part}b'); })()",
    ]) {
      try {
        evaluate(s);
      } catch (e) {
        final shown = caught(e).replaceAllMapped(RegExp('[\n\r\u2028\u2029]'),
            (m) => '<${m[0]!.codeUnitAt(0)}>');
        print('name $title: ${shown.replaceAll('n' * 2000, '<long>')}');
      }
    }
  });
}

Future<void> main() async {
  showAll();
  names();
  for (final s in [
    '((o) => o.x)(null)',
    '((o) => o.f())({})',
    'throw new RangeError("r")',
    'throw new Error("e")'
  ]) {
    print('later: $s');
    try {
      await Future.value(1).then((_) => evaluate(s));
    } catch (e, st) {
      print('  ${caught(e)} ${'$st'.isNotEmpty}');
    }
    final done = Completer<void>();
    runZonedGuarded(() => scheduleMicrotask(() => evaluate(s)), (e, st) {
      print('  ${caught(e)}');
      done.complete();
    });
    await done.future;
  }
  // The reason of a promise is not a caught error: it stays as it is.
  for (final s in ['new TypeError("t")', 'new RangeError("r")', '"text"']) {
    print('rejected: $s');
    try {
      await (evaluate('Promise.reject($s)') as JSPromise).toDart;
    } catch (e) {
      print('  ${caught(e)}');
    }
  }
  // An object of JavaScript that Dart throws is the one that is caught.
  for (final s in [
    'new Error("e")',
    'new TypeError("t")',
    'Object.freeze({})',
    'new String("s")',
    '({a: 1})'
  ]) {
    final v = evaluate(s)!;
    try {
      throw v;
    } catch (e, st) {
      print(
          'thrown in Dart: $s ${identical(e, v)} ${caught(e)} ${'$st'.isNotEmpty}');
    }
  }
}
