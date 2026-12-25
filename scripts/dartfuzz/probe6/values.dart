import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String source);

void show(String what, Object? value) {
  for (final (name, text) in [
    ('toString', () => '$value'),
    ('type', () => '${value.runtimeType}'),
    ('safe', () => Error.safeToString(value)),
    ('is Error', () => '${value is Error} ${value is Exception}'),
    ('cast', () => '${value as Map}'),
  ]) {
    try {
      print('$what, $name: ${text()}');
    } catch (e) {
      print('$what, $name throws $e');
    }
  }
}

void main() {
  for (final s in [
    'new Error("e")',
    'new RangeError("r")',
    'new TypeError("t")',
    'new SyntaxError("s")',
    'null.x === 1 || 0',
    'new Number(3)',
    'new String("s")',
    'new Boolean(true)',
    'Symbol("s")',
    '10n',
  ]) {
    try {
      show(s, evaluate(s));
    } catch (e) {
      print('$s throws $e');
    }
  }
  show('[1]', evaluate('[1]'));
  show('<int>[1]', <int>[1]);
  show('<dynamic>[1]', <dynamic>[1]);
}
