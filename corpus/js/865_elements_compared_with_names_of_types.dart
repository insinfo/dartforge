// A comparison of an element (`list[i] == x`), a name that is a type
// variable, a typed call and a generic enum, together.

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

/// Hidden by the type variables below.
class T {}

class Box<T> {
  final List<Object?> items;
  Box(this.items);
  bool isArgument(int i) => items[i] == T;
  bool isArgumentInClosure(int i) => [i].map((k) => items[k] == T).first;
  bool isList(int i) => items[i] == List<T>;
  bool isOf<S>(int i) => items[i] == S || items[i] == T;
}

enum Cell<V> {
  one<int>(1),
  half<double>(0.5),
  word<String>('w'),
  none<Null>(null);

  final V value;
  const Cell(this.value);

  bool first() => values[0] == this;
  bool same(List<V> others) => others[0] == value;
  static List<bool> against(Object? x) => [
        for (var i = 0; i < values.length; i++) [values[i].value][0] == x
      ];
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

/// The same members, all through `noSuchMethod`.
class Ghost implements List<int> {
  final log = <String>[];
  @override
  dynamic noSuchMethod(Invocation i) {
    log.add('${i.memberName}${i.positionalArguments}');
    return i.isGetter ? 1 : 7;
  }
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

class Holder {
  final List<Object?> list;
  Holder(this.list);
  Holder? get self => this;
}

bool at<E>(List<E> list, int i, E x) => list[i] == x;
bool notAt<E>(List<E> list, int i, E x) => !(list[i] != x) == false;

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

void chains(Holder? h) {
  final x = h == null ? null : 1;
  show('chain 1', () => h?.list[0] == 1);
  show('chain null', () => h?.list[0] == null);
  show('chain not', () => h?.list[0] != 1);
  show('chain x', () => h?.list[0] == x);
  show('chain parentheses', () => (h?.list)?[0] == x);
  show('chain longer', () => h?.self?.list[0] == x);
  show('chain of two', () => h?.list[0] == h?.list[0]);
}

void main() {
  final ints = Row<List<int>>([
    [1, 2],
    [3],
  ]);
  show(
      'row int',
      () => [
            ints.starts(1),
            ints.starts(1.0),
            ints.starts('1'),
            ints.starts(null)
          ]);
  show(
      'row double',
      () => [
            Row([
              <double>[-0.0]
            ]).starts(0),
            Row([
              <double>[double.nan]
            ]).starts(double.nan)
          ]);
  show(
      'row num',
      () => [
            Row([
              <num>[1, 2.5]
            ]).starts(1),
            Row<Numbers>([
              <int>[1]
            ]).starts(1.0)
          ]);
  show(
      'row list',
      () => [
            ints.holds(ints.rows[0]),
            ints.holds([1, 2]),
            ints.find(ints.rows[1])
          ]);

  final box = Box<int>([int, String, 3, null, List<int>, T]);
  show('argument', () => [for (var i = 0; i < 6; i++) box.isArgument(i)]);
  show('argument in closure',
      () => [for (var i = 0; i < 6; i++) box.isArgumentInClosure(i)]);
  show('list of it', () => [for (var i = 0; i < 6; i++) box.isList(i)]);
  show('of method', () => [for (var i = 0; i < 6; i++) box.isOf<String>(i)]);
  show('argument of ints', () => Box<int>(<int>[3]).isArgument(0));
  show('class T', () => [T][0] == T);
  hiddenLocal();

  show('cell first', () => [for (final c in Cell.values) c.first()]);
  show(
      'cell same',
      () => [
            Cell.one.same([1]),
            Cell.half.same([0.5]),
            Cell.word.same(['x']),
            Cell.none.same([null])
          ]);
  show('cell 1', () => Cell.against(1));
  show('cell 1.0', () => Cell.against(1.0));
  show('cell null', () => Cell.against(null));

  final doubled = Doubled([1, 2, 3]);
  final List<int> asList = doubled;
  show(
      'doubled',
      () => [
            asList[1] == 4,
            asList[1] == 2,
            asList.indexOf(6),
            asList.contains(5),
            at<int>(asList, 0, 2)
          ]);
  show('doubled reads', () => doubled.log.join());
  final ghost = Ghost();
  final List<int> asGhost = ghost;
  show('ghost',
      () => [asGhost[5] == 7, at<int>(asGhost, 9, 8), asGhost.length == 1]);
  show('ghost calls', () => ghost.log.length);

  show('strict', () => [Strict(1)][0] == Strict(1));
  show('strict null', () => <Object?>[Strict(1)][0] == null);
  show('strict on the right', () => <Object?>[1][0] == Strict(1));
  show('strict in indexOf',
      () => <Object>[1, 'a', Strict(2)].indexOf(Strict(2)));

  show(
      'at',
      () => [
            at<num>(<int>[1], 0, 1.0),
            at<num?>(<num?>[null], 0, null),
            at<Object>(<double>[2], 0, 2),
            at([true], 0, true)
          ]);
  show(
      'not at',
      () => [
            notAt<num>(<int>[1], 0, 1.0),
            notAt<num>(<double>[1], 0, 2)
          ]);
  show('at checked', () => at<Object>(<int>[1], 0, 'a'));

  final dynamic finder = Finder<num>(<int>[1, 2, 3]);
  show('dynamic', () => finder.when<String>(2.0, (num n) => 'found $n', 'no'));
  show('dynamic other',
      () => finder.when<String>(9, (num n) => 'found $n', 'no'));

  final sum = Sum<int>();
  final dynamic unknown = sum;
  show('sum', () => (sum + 1 + 2).log[1] == 2);
  show('sum dynamic', () => (unknown + 3).log[2] == 3);
  show('string dynamic', () => <Object?>[('a' as dynamic) + 'x'][0] == 'ax');
  show('sum kept', () => sum.log);

  for (final maker in [Maker(), null]) {
    final site = Site<int>(maker);
    show('made', () => site.made(1));
    show('is T', site.isT);
    show('tear-off', () => site.tearOff(1));
    show('made dynamic', () => site.dynamically(maker, 1));
  }

  chains(Holder([1, 2]));
  chains(Holder(<int>[1]));
  chains(Holder([null]));
  chains(null);
}
