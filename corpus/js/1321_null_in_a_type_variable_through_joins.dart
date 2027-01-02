// A value of type `T`, or of an extension type over a type that lets `null` in, is not
// an `Object` just because the type has no `?`: in the patterns and the tests of it,
// alone, inside a list, a record or a class, and after `?:` and `??` join it with
// another type (JS253).
import 'dart:async';

extension type Wrap(Object? value) {}
extension type WrapInt(int? value) {}
extension type WrapOf<T>(T value) {}

String wrap(Wrap x) => switch (x) { Object() => 'object', _ => 'other' };
String wrapInt(WrapInt x) => switch (x) { int() => 'int', _ => 'other' };
String wrapOf<T>(WrapOf<T> x) => switch (x) { Object() => 'object', _ => 'other' };
bool wrapIs(Wrap x) => x is Object;
Object wrapAs(Wrap x, bool b) => (b ? x : 1) as Object;
String two<A, B extends A>(A a, B b, bool c) {
  final v = c ? a : b;
  return switch (v) { Object() => 'object', _ => 'other' };
}
String twoFree<A, B>(A a, B b, bool c) {
  final v = c ? a : b;
  return switch (v) { Object _ => 'object', _ => 'other' };
}
String elvis<A>(A a, A b) {
  final v = a ?? b;
  return switch (v) { Object _ => 'object', _ => 'other' };
}
String lists<T>(bool b, List<T> x, List<Object> y) {
  final v = b ? x : y;
  return switch (v) { List<Object> _ => 'objects', _ => 'other' };
}
String maps<T>(bool b, Map<String, T> x, Map<String, Object> y) {
  final v = b ? x : y;
  return '${v is Map<String, Object>}';
}
String functions<T>(bool b, T Function() x, Object Function() y) {
  final v = b ? x : y;
  return '${v is Object Function()}';
}
String records<T>(bool b, (T, int) x, (Object, int) y) {
  final v = b ? x : y;
  return switch (v) { (Object(), _) => 'object', _ => 'other' };
}
String futures<T>(FutureOr<T> x) => x is Object ? 'object' : 'other';
String nested<T>(T x) => switch ((a: x, b: [x])) {
      (a: Object(), b: _) => 'object',
      (a: _, b: [Object()]) => 'element',
      _ => 'other',
    };
String when<T>(T x) => switch (x) { Object o when o != 5 => 'object', null => 'null', _ => 'rest' };
String negated<T>(T x) {
  if (x is! Object) return 'null';
  return 'object ${x.hashCode == x.hashCode}';
}
String collection<T>(List<T> xs) => '${[for (final x in xs) if (x case final Object o) o else 'none']}';
String assign<T>(T x) {
  Object? out;
  final r = <Object?>[x];
  if (r case [Object o]) out = o;
  return '$out';
}
String late_<T>(T x) {
  late final Object y = (x ?? 'default') as Object;
  return '$y';
}
T? same<T extends Object?>(T x) => x is Object ? x : null;

class Cell<T> {
  final T value;
  const Cell(this.value);
  bool get filled => value is Object;
  String show() => switch (this) { Cell(value: final Object v) => 'v$v', Cell() => 'empty' };
  Object orElse(Object other) => value is Object ? value as Object : other;
  Cell<Object>? cast() => this is Cell<Object> ? this as Cell<Object> : null;
}

void main() {
  for (final int? v in [null, 1]) {
    print('--- $v');
    print(wrap(Wrap(v)));
    print(wrapInt(WrapInt(v)));
    print(wrapOf<int?>(WrapOf(v)));
    print(wrapIs(Wrap(v)));
    print(two<Object?, int?>(v, v, true));
    print(two<Object?, int?>(v, v, false));
    print(twoFree<int?, String?>(v, null, true));
    print(twoFree<int?, String?>(v, null, false));
    print(elvis<int?>(null, v));
    print(lists<int?>(true, [v], [1]));
    print(maps<int?>(true, {'a': v}, {}));
    print(functions<int?>(true, () => v, () => 1));
    print(records<int?>(true, (v, 1), (1, 1)));
    print(futures<int?>(v));
    print(nested<int?>(v));
    print(when<int?>(v));
    print(negated<int?>(v));
    print(collection<int?>([v, 2]));
    print(assign<int?>(v));
    print(late_<int?>(v));
    print(same<int?>(v));
    final Cell<int?> cell = Cell(v);
    print(cell.filled);
    print(cell.show());
    print(cell.orElse('other'));
    print(cell.cast());
  }
}
