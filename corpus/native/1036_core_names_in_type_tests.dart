// Names of `dart:core` declared by the program in type tests, patterns, `catch`
// clauses and type arguments; `int` and `double` are `Comparable`, and `bool` is not.
import 'dart:core';
import 'dart:core' as core;

class Exception {}

class Error {}

class StateError {}

class Iterable<T> {}

class num {
  final int value;
  num(this.value);
}

class Holder<Object> {
  bool holds(dynamic x) => x is List<Object?>;
  bool holdsValue(dynamic x) => x is Object;
  bool scalar(int x) => x is Object;
}

class Comparable<T> {}

String caught(void Function() f) {
  try {
    f();
    return 'nothing';
  } on StateError {
    return 'mine';
  } on Exception {
    return 'my exception';
  } on Error {
    return 'my error';
  } on core.StateError {
    return 'core';
  } on core.Exception {
    return 'core exception';
  }
}

String matched(dynamic x) => switch (x) {
      num(:final value) => 'num $value',
      Comparable() => 'mine',
      core.num() => 'core num',
      _ => 'other',
    };

String matchedInt(int x) => switch (x) {
      num() => 'num',
      Comparable() => 'mine',
      core.Comparable() => 'core',
      _ => 'other',
    };

void main() {
  print(caught(() => throw StateError()));
  print(caught(() => throw core.StateError('x')));
  print(caught(() => throw Exception()));
  print(caught(() => throw core.Exception('x')));
  print(caught(() => throw Error()));
  print([matched(num(4)), matched(3), matched(Comparable<int>()), matched('x'), matchedInt(3)]);
  print([Holder<int>().holds(<String>['a']), Holder<int>().holds(<int?>[1]), Holder<String>().holdsValue(1), Holder<String>().scalar(1), Holder<int>().scalar(1)]);
  final i = 5;
  final b = i > 4;
  print([i is Comparable<int>, i is core.Comparable<core.num>, i is Comparable<dynamic>, b is core.Comparable, i is Comparable<Object?>]);
  print([<int>[1] is Iterable<int>, <int>[1] is core.Iterable<int>, <int>[1] is Iterable, <int>[1] is Iterable<dynamic>]);
  print([i is Comparable?, b is core.Comparable?, i is core.Object?]);
  comparables(3, 1.5, true, null);
}

/// The values arrive in registers, and their classes are known to the compiler.
void comparables(int x, double d, bool b, bool? none) {
  print([x is core.Comparable, d is core.Comparable, b is core.Comparable, b is! core.Comparable]);
  print([x is core.num, d is core.num, b is core.Object, none is core.Comparable?, none is core.Comparable]);
  for (final f in [
    () => b as core.Comparable,
    () => x as core.Comparable,
    () => d as core.Comparable<core.num>,
    () => b as core.Comparable?,
  ]) {
    try {
      print(f());
    } on TypeError {
      print('TypeError');
    }
  }
  print(switch (b) { core.Comparable() => 'matched', _ => 'no match' });
  print(switch (x) { core.Comparable() => 'matched', _ => 'no match' });
}
