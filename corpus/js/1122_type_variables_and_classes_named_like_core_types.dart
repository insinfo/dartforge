// A type variable named like a type of the core comes before it, as a type
// argument too (`x is List<Object?>` in `f<Object>`), and so does a class of
// the program named `FutureOr`, `Never` or `Null` (N297).
import 'dart:async' as a;
import 'dart:core' as core;
import 'dart:core' hide Never, Null;

class Never {
  final int n = 1;
}

class Null {
  final int n = 2;
}

class FutureOr<T> {
  T? value;
}

typedef Alias = FutureOr<Never>;

class Holds<T> {
  bool call(Object? o) => o is T;
}

bool either(Object? o) => o is FutureOr<int>;
bool alias(Object? o) => o is Alias;
bool raw(Object? o) => o is FutureOr;
bool of<FutureOr>(Object? o) => o is FutureOr;
bool real(Object? o) => o is a.FutureOr<int>;
bool really(Object? o) => o is core.Null;
int kind(Object? o) =>
    switch (o) { Never() => 1, Null() => 2, FutureOr<int>() => 3, _ => 4 };

class Box<Object> {
  bool list(x) => x is List<Object?>;
  bool value(x) => x is Object;
  bool map(x) => x is Map<String, Object?>;
  List<Object?> cast(x) => x as List<Object?>;
  int kind(x) => switch (x) { List<Object?>() => 1, Object() => 2, _ => 3 };
}

bool list<Object>(x) => x is List<Object?>;
bool closure<Object>(x) => (() => x is List<Object?>)();
bool never<Never>(x) => x is Never;
bool nil<Null>(x) => x is Null;
bool number<num>(x) => x is num;
bool inner(x) {
  bool f<Object>(y) => y is List<Object?>;
  return f<int>(x);
}

Type literal<Never>() => Never;

String caught<Exception>(void Function() f) {
  try {
    f();
  } on Exception catch (e) {
    return 'on $e';
  } catch (_) {
    return 'other';
  }
  return 'none';
}

void main() {
  for (final v in [
    Never(),
    Null(),
    FutureOr<int>(),
    FutureOr<Never>(),
    1,
    null,
    Future.value(1)
  ]) {
    print([either(v), alias(v), raw(v), of<String>(v), real(v), really(v)]);
    print([
      kind(v),
      Holds<Never>()(v),
      Holds<Null>()(v),
      Holds<FutureOr<int>>()(v),
      Holds<a.FutureOr<int>>()(v)
    ]);
  }
  Object f(FutureOr<int> x, Never y) => 1;
  print([
    f is Object Function(FutureOr<int>, Never),
    f is Object Function(int, Null)
  ]);

  for (final x in [
    <String>['a'],
    <int>[1],
    <int?>[1],
    <String, String>{},
    <String, int>{},
    1,
    'a',
    null
  ]) {
    final b = Box<int>();
    print([b.list(x), b.value(x), b.map(x), b.kind(x)]);
    print([list<int>(x), closure<int>(x), inner(x)]);
    print([never<int>(x), nil<int>(x), number<String>(x)]);
    try {
      print(b.cast(x).length);
    } on TypeError {
      print('TypeError');
    }
  }
  print(literal<int>() == int);
  print(caught<int>(() => throw 1));
  print(caught<int>(() => throw FormatException('x')));
}
