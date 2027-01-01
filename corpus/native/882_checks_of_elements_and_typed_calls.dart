// The checks that remain when an element is compared, a type variable names
// the argument and a typed call skips the checked entry: each one throws.

import 'dart:collection';

typedef Numbers<X extends num> = List<X>;

/// The raw alias in the bound is `List<num>`.
class Row<T extends Numbers> {
  final List<T> rows;
  Row(this.rows);
  bool starts(Object? x) => rows[0][0] == x;
  bool holds(T x) => rows[0] == x;
  int find(T x) => rows.indexOf(x);
}

/// Answers from its own `[]` and `length`, which the lists of the SDK call
/// through the typed entry.
class Doubled extends ListBase<int> {
  final List<int> inner;
  final log = <String>[];
  Doubled(this.inner);
  @override
  int get length => inner.length;
  @override
  set length(int n) => inner.length = n;
  @override
  int operator [](int i) {
    log.add('[$i]');
    return inner[i] * 2;
  }

  @override
  void operator []=(int i, int v) => inner[i] = v;
}

/// `==` with a covariant parameter: the call checks it.
class Strict {
  final int id;
  Strict(this.id);
  @override
  bool operator ==(covariant Strict other) => id == other.id;
  @override
  int get hashCode => id;
}

class Finder<E> {
  final List<E> list;
  Finder(this.list);

  /// A generic method of a generic class, called dynamically below.
  R when<R>(E x, R Function(E) then, R other) {
    for (var i = 0; i < list.length; i++) {
      if (list[i] == x) return then(list[i]);
    }
    return other;
  }
}

/// An operator with a checked parameter, called typed and dynamically.
class Sum<E> {
  final log = <Object?>[];
  Sum<E> operator +(E x) {
    log.add(x);
    return this;
  }
}

/// Generic members at the end of a `?.` chain, with a type variable.
class Maker {
  List<S> make<S>(S x) => <S>[x];
  Type Function() typeOf<S>() => () => S;
}

class Site<T> {
  final Maker? maker;
  Site(this.maker);
  bool? made(T x) => maker?.make<T>(x)[0] == x;
  bool isT() => maker?.typeOf<T>()() == T;
  Object? tearOff(T x) {
    final List<T> Function(T)? f = maker?.make;
    return f == null ? null : f(x)[0] == x;
  }

  bool dynamically(dynamic m, Object? x) => m?.make<T>(x)[0] == x;
}

String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on TypeError {
    return 'TypeError';
  } on RangeError {
    return 'RangeError';
  }
}

void show(String name, Object? Function() body) =>
    print('$name: ${attempt(body)}');

void hiddenLocal() {
  // The type variable `T` hides the local `T`.
  var T = 3;
  bool inner<T>(List<Object?> list, int i) => list[i] == T;
  show('local', () => [3][0] == T);
  show(
      'inner int',
      () => [
            inner<int>([3, int], 0),
            inner<int>([3, int], 1)
          ]);
  show('inner ints', () => inner<int>(<int>[3], 0));
  show('inner doubles', () => inner<double>(<double>[3], 0));
  T = 4;
  show(
      'local again',
      () => [
            for (var i = 0; i < 2; i++) <int>[3, 4][i] == T
          ]);
}

void main() {
  final ints = Row<List<int>>([
    [1, 2],
  ]);
  show('row', () => ints.holds(ints.rows[0]));
  show('row checked', () => (ints as Row<Numbers>).holds(<num>[1]));
  show('row checked in find', () => (ints as Row<Numbers>).find(<num>[1]));

  final List<int> doubled = Doubled([1, 2, 3]);
  show('doubled', () => doubled[2] == 6);
  show('doubled range', () => doubled[3] == 1);
  show('range', () => <int>[1][1] == 1);
  show('negative', () => <Object?>[1][-1] == 1);

  show('strict checked', () => <Object?>[Strict(1)][0] == 1);
  show('strict null', () => <Object?>[Strict(1)][0] == null);
  show('strict in indexOf', () => <Object>[Strict(1)].indexOf(1));

  final dynamic finder = Finder<num>(<int>[1, 2, 3]);
  show('dynamic', () => finder.when<String>(2.0, (num n) => 'found $n', 'no'));
  show('dynamic element',
      () => finder.when<String>('2', (num n) => 'found $n', 'no'));
  show(
      'dynamic result', () => finder.when<String>(2, (num n) => 'found $n', 0));
  show(
      'dynamic both', () => finder.when<String>('2', (num n) => 'found $n', 0));

  final sum = Sum<int>();
  final dynamic unknown = sum;
  show('sum', () => (sum + 1).log.length);
  show('sum checked', () => unknown + 'x');
  show('sum covariant', () => (sum as Sum<Object>) + 'x');
  show('sum kept', () => sum.log);

  for (final maker in [Maker(), null]) {
    show('made', () => Site<int>(maker).dynamically(maker, 1));
    show('made checked', () => Site<int>(maker).dynamically(maker, 'x'));
  }
}
