// Objects and functions of JavaScript without a class in Dart: their type, the
// text of `Error.safeToString` and their own text, then the messages of errors.
import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String s);

const values = [
  'new Map()',
  '({})',
  '({a: 1})',
  'new Set()',
  'new WeakMap()',
  'Promise.resolve(1)',
  'new Date(0)',
  '/a/',
  'new (class Foo {})()',
  'new (class extends Map {})()',
  'new (class {})()',
  '(function named() {})',
  '(() => 1)',
  '(class Baz {})',
  'Math.max',
  'Symbol("s")',
  '10n',
  'new BigInt64Array(1)',
  '[].values()',
  '(function*() {})()',
  '(async function() {})',
  '({constructor: 1})',
  'new (class T { get [Symbol.toStringTag]() { return "Tagged"; } })()',
  'new WeakRef({})',
];

void show(String name, Object? value) {
  final text = name.contains('Date') ? '' : '$value';
  print('$name: ${value.runtimeType} | ${Error.safeToString(value)} | $text');
}

class Box<T> {
  int call(int x) => x;
}

void main() {
  for (final v in values) {
    show(v, evaluate(v));
  }
  final Object exported = ((int a) => a).toJS;
  print('${exported.runtimeType} ${Error.safeToString(exported)} '
      '${'$exported'.startsWith('JavaScript function for Closure')}');
  for (final Object? value in [1, 1.5, 'a', null, true, Box<int>(), (1, a: 2), main]) {
    print('${value.runtimeType == evaluate('({})').runtimeType}');
  }
  final Object map = evaluate('new Map()')!;
  print(map.runtimeType == evaluate('({})').runtimeType);
  print(map.runtimeType == evaluate('(() => 1)').runtimeType);
  print(ArgumentError.value(map, 'n'));
  for (final f in <void Function()>[
    () => map as int,
    () => (evaluate('({})') as Object) as String,
    () => (evaluate('(() => 1)') as Object) as List<int>,
    () => <Object>[map].cast<Box<int>>().first,
  ]) {
    try {
      f();
    } catch (e) {
      print(e);
    }
  }
}
