// `for (… in a)` with `a` of type `T extends dynamic`, also as `T?` or as another type
// variable promoted to `T`: the compilers see `dynamic`, so the value is converted to an `Iterable` or a `Stream`, and each element
// to the type of the variable, when the loop runs.
import 'dart:async';

int whole = 0;

class Plain {}

Object? each<T extends dynamic>(T a) {
  final out = <Object?>[];
  for (final e in a) {
    out.add(e);
  }
  return out;
}

Object? typed<T extends dynamic>(T a) {
  var sum = 0;
  for (int e in a) {
    sum += e;
  }
  return sum;
}

Object? member<T extends dynamic>(T a) {
  final out = <Object?>[];
  for (var e in a) {
    out.add(e.isEven);
  }
  return out;
}

Object? existing<T extends dynamic>(T a) {
  int last = -1;
  for (last in a) {}
  return last;
}

Object? outside<T extends dynamic>(T a) {
  for (whole in a) {}
  return whole;
}

Object? maybe<T extends dynamic>(T? a) => [for (final e in a) '$e'];
Object? ints<T extends dynamic>(T a) => <int>[for (final e in a) e];
Object? chain<X extends dynamic, T extends X>(T a) => [for (var e in a) e];

Object? promoted<T extends dynamic>(T a) {
  var sum = 0;
  if (a is List<int>) {
    for (final e in a) {
      sum += e;
    }
  }
  return sum;
}

Object? anything<U, T extends dynamic>(U a) {
  final out = <Object?>[];
  if (a is T) {
    for (final e in a) {
      out.add(e);
    }
  }
  return out;
}

Object? anythingTyped<U, X extends dynamic, T extends X>(U a) =>
    a is T ? [for (int e in a) e] : null;

Object? present<T extends dynamic>(T? a) => a != null ? [for (final e in a) e] : null;

Future<Object?> laterAnything<U, T extends dynamic>(U a) async {
  a as T;
  return [await for (final e in a) e];
}

class Holder<T extends dynamic> {
  final T value;
  Holder(this.value);
  Object? all() => [for (final e in value) e];
}

Future<Object?> later<T extends dynamic>(T a) async {
  final out = <Object?>[];
  await for (final e in a) {
    out.add(e);
  }
  return out;
}

Future<Object?> laterTyped<T extends dynamic>(T a) async {
  var sum = 0;
  await for (int e in a) {
    sum += e;
  }
  return sum;
}

Future<Object?> laterList<T extends dynamic>(T a) async =>
    [await for (final e in a) e];

Future<void> show(String name, FutureOr<Object?> Function() f) async {
  try {
    print('$name ${await f()}');
  } on TypeError {
    print('$name type error');
  } on NoSuchMethodError {
    print('$name no such member');
  }
}

Future<void> main() async {
  final values = <String, Object? Function()>{
    'ints': () => <int>[1, 2],
    'mixed': () => <Object?>[1, 'b'],
    'set': () => {3, 4},
    'empty': () => const [],
    'lazy': () => [5, 6].map((e) => e * 2),
    'int': () => 1,
    'text': () => 'ab',
    'null': () => null,
    'map': () => {1: 2},
    'plain': () => Plain(),
    'stream': () => Stream.fromIterable([7, 8]),
    'mixed stream': () => Stream.fromIterable([7, 'b']),
  };
  for (final MapEntry(key: name, value: make) in values.entries) {
    await show('$name each', () => each(make()));
    await show('$name typed', () => typed(make()));
    await show('$name member', () => member(make()));
    await show('$name existing', () => existing(make()));
    await show('$name outside', () => outside(make()));
    await show('$name maybe', () => maybe(make()));
    await show('$name ints', () => ints(make()));
    await show('$name chain', () => chain(make()));
    await show('$name promoted', () => promoted(make()));
    await show('$name anything', () => anything<Object?, dynamic>(make()));
    await show('$name anything typed', () => anythingTyped<Object?, dynamic, dynamic>(make()));
    await show('$name present', () => present(make()));
    await show('$name later anything', () => laterAnything<Object?, dynamic>(make()));
    await show('$name holder', () => Holder(make()).all());
    await show('$name later', () => later(make()));
    await show('$name later typed', () => laterTyped(make()));
    await show('$name later list', () => laterList(make()));
  }
}
