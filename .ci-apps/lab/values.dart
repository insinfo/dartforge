import 'dart:async';
import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String source);

const realm = "process.getBuiltinModule('vm').runInNewContext";

const values = [
  'new String("s")', 'new String("")', 'new Number(3)', 'new Number(1.5)', 'new Number(-0)',
  'new Boolean(true)', 'new Boolean(false)', 'Object(Symbol("s"))', 'Object(10n)',
  'Symbol("s")', 'Symbol()', '10n',
  'new Date(NaN)', '(function named(a) { return a; })', '((a) => a)', '(class Foo {})',
  'Object.create(null)', '({a: 1})', 'new (class Foo {})()',
  'new (class Foo { toString() { return "foo"; } })()',
  'new Error("e")', 'new RangeError("r")', 'new TypeError("t")', 'new SyntaxError("s")',
  'new AggregateError([], "a")', 'new (class Mine extends TypeError {})("m")',
  'new Proxy({}, {})', 'new Proxy(function() {}, {})', 'new Proxy([1], {})',
  'new Proxy({}, {get() { return 1; }})',
  'new Proxy({}, {getPrototypeOf() { throw new Error("trap"); }})',
  '(() => { const r = Proxy.revocable({}, {}); r.revoke(); return r.proxy; })()',
  '({toString() { throw new Error("no text"); }})', '({toString() { throw "a text"; }})',
  '({toString() { return 5; }})', '({toString() { return null; }})', '({toString() { return {}; }})',
  '({toString: 5})', '({toString: null, valueOf() { return 7; }})', '({[Symbol.toPrimitive](h) { return "p " + h; }})',
  '({constructor: 5})', '({constructor: null})', '({constructor: {name: 5}})',
  '({get [Symbol.toStringTag]() { throw new Error("tag"); }})',
  '/a/g', 'new Map()', 'Promise.resolve(1)', 'new WeakMap()', '(function*() {})()',
  '(function() { return arguments; })(1)', 'Object.freeze({})', 'Object.freeze(new TypeError("frozen"))',
  '[1, "a"]', 'Math', 'JSON', 'Object.prototype', 'String.prototype', 'Number.prototype', 'Array.prototype', 'Error.prototype', 'Function.prototype',
  '$realm("({a: 1})")', '$realm("new Map()")', '$realm("[1]")', '$realm("new Error(\'e\')")', '$realm("new TypeError(\'e\')")',
  '$realm("(function f() {})")', '$realm("new String(\'s\')")', '$realm("new Uint8Array(2)")', '$realm("Object.create(null)")',
];

void attempt(String what, Object? Function() f) {
  try {
    print('  $what: ${f()}');
  } catch (e) {
    String text;
    try {
      text = '$e';
    } catch (_) {
      text = '(no text)';
    }
    print('  $what throws $text');
  }
}

void show(Object v) {
  attempt('interpolated', () => '$v');
  attempt('toString', () => v.toString());
  attempt('toString of dynamic', () => (v as dynamic).toString());
  attempt('tear-off', () => v.toString.call());
  attempt('in a list', () => [v].toString());
  attempt('buffer', () => (StringBuffer()..write(v)).toString());
  attempt('safe', () => Error.safeToString(v));
  attempt('type', () => v.runtimeType);
  attempt('cast', () => v as Map);
  attempt('generic cast', () => <T>(Object o) { return o as T; }<Comparable<Object?>>(v));
  attempt('is', () => [
        v is String, v is num, v is int, v is double, v is bool, v is List, v is Function, v is Error, v is Exception,
        v is Comparable, v is Pattern, v is TypeError, v is NoSuchMethodError, v is ArgumentError, v is Iterable,
      ].map((b) => b ? '1' : '0').join());
  attempt('equal', () => '${v == v} ${v == 's'} ${v == 3} ${3 == v} ${'s' == v} ${v == true} ${identical(v, v)}');
  attempt('hashCode', () => v.hashCode == v.hashCode);
  attempt('tear-offs', () => v.toString == v.toString);
  attempt('set', () => {v}.contains(v));
}

const throwers = [
  'null.x', 'undefined.x', 'null.f()', 'undefined.f()', '((o) => o.x)(null)', '((o) => o.f())(null)', '((o) => o.x)(undefined)', '((o) => o.f())(undefined)',
  '((o) => o.x = 1)(null)', '((o) => { const {a} = o; })(null)',
  '({}).f()', '((o) => o.f(1, 2))({toString() { return "text"; }})', '((o) => o.a.b())({a: {}})', '((o) => o.f())({f: null})', '((f) => f())(3)', '(3)()', 'null()', '((o) => o["a b"]())({})', 'new (3)()',
  'notDeclared', 'new Array(-1)', '(1.5).toFixed(200)', '"a".repeat(-1)', 'BigInt("x")', '1n + 1', 'Symbol() + ""',
  '(function f() { f(); })()', 'throw new TypeError("t")', 'throw new TypeError("")', 'throw new TypeError("o.f is not a function")', 'throw new RangeError("r")', 'throw new RangeError("")', 'throw new Error("e")', 'throw new SyntaxError("s")',
  'throw "text"', 'throw 5', 'throw null', 'throw undefined', 'throw true', 'throw {}', 'throw {message: "m"}', 'throw Object.freeze({})', 'throw Object.freeze(new TypeError("frozen"))', 'throw Object.create(null)', 'throw new String("s")', 'throw Symbol("s")', 'throw 10n',
  'throw new (class Mine extends RangeError {})("mine")', 'throw Object.assign(new TypeError(), {message: 5})', 'throw new DOMException("d", "SyntaxError")',
  '$realm("null.x")', '$realm("new Array(-1)")', 'const a = 1; a = 2;', '"x" in "y"', '({}) instanceof 5',
];

void report(String how, Object e, StackTrace? st) {
  attempt(how, () => '$e | ${e.runtimeType} | ${Error.safeToString(e)}');
  attempt('  is', () => [
        e is Error, e is Exception, e is TypeError, e is NoSuchMethodError, e is ArgumentError, e is RangeError, e is StackOverflowError, e is String,
      ].map((b) => b ? '1' : '0').join());
  if (e is Error) attempt('  has a trace', () => e.stackTrace != null);
}

Future<void> main() async {
  for (final s in values) {
    print(s);
    Object? v;
    try {
      v = evaluate(s);
    } catch (e) {
      print('  not evaluated: $e');
      continue;
    }
    if (v == null) {
      print('  null');
      continue;
    }
    show(v);
  }
  for (final s in throwers) {
    print(s);
    Object? first;
    try {
      try {
        evaluate(s);
      } catch (e, st) {
        first = e;
        report('caught', e, st);
        rethrow;
      }
    } catch (e, st) {
      print('  again: ${identical(e, first)}');
    }
    final body = 'new Promise((_, reject) => { try { $s } catch (e) { reject(e); } })'.replaceAll('{ throw', '{ throw');
    try {
      await (evaluate(body) as JSPromise).toDart;
    } catch (e, st) {
      report('rejected', e, st);
    }
    try {
      await Future(() => evaluate(s));
    } catch (e, st) {
      report('in a future', e, st);
    }
    try {
      await Future.value(1).then((_) => evaluate(s));
    } on TypeError catch (e) {
      report('on TypeError', e, null);
    } on NoSuchMethodError catch (e) {
      report('on NoSuchMethodError', e, null);
    } on ArgumentError catch (e) {
      report('on ArgumentError', e, null);
    } on Error catch (e) {
      report('on Error', e, null);
    } catch (e) {
      report('on anything', e, null);
    }
    final done = Completer<void>();
    runZonedGuarded(() => scheduleMicrotask(() => evaluate(s)), (e, st) {
      report('zone', e, st);
      done.complete();
    });
    await done.future;
  }
  for (final s in ['new Error("e")', 'new TypeError("t")', 'Object.freeze({})', 'new String("s")', '({a: 1})', 'Object.create(null)', 'new Proxy({}, {})']) {
    print('thrown in Dart: $s');
    final v = evaluate(s)!;
    try {
      throw v;
    } catch (e, st) {
      print('  the same: ${identical(e, v)}');
      report('caught', e, st);
    }
    try {
      await Future.error(v);
    } catch (e) {
      print('  the same: ${identical(e, v)}');
    }
  }
}
