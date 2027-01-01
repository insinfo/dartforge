// Classes of the program with names of `dart:core`, as receivers of operators
// and of members.
import 'dart:core' as core;
import 'dart:core' show print, override, Object;

class String {
  final core.int v;

  String(this.v);

  @override
  core.bool operator ==(Object o) => o is String && o.v == v;

  @override
  core.int get hashCode => v;

  core.String operator +(Object o) => 'plus $v $o';

  core.String operator *(core.int n) => 'times $v $n';

  core.String operator [](core.int i) => 'at $v $i';

  core.int get length => -v;

  core.bool get isEmpty => v == 1;

  String operator -(String o) => String(v - o.v);

  core.int compareTo(String o) => o.v - v;

  @override
  core.String toString() => 'mine$v';
}

class int {
  final core.num v;

  int(this.v);

  core.String operator +(Object o) => 'int plus $v $o';

  core.String operator <(Object o) => 'less $v $o';

  core.bool get isEven => true;

  @override
  core.bool operator ==(Object o) => o is int;

  @override
  core.int get hashCode => 1;
}

class double {
  core.String operator /(Object o) => 'over $o';

  core.String operator -() => 'minus';
}

class bool {
  core.String operator &(Object o) => 'and $o';
}

class List<T> {
  final T only;

  List(this.only);

  core.String operator [](core.int i) => 'item $i $only';

  void operator []=(core.int i, T v) => print('set $i $v');

  core.int get length => 77;

  void add(T v) => print('add $v');

  core.Iterable<T> get all => [only];
}

class Map<K, V> {
  core.String operator [](Object? k) => 'key $k';

  void operator []=(K k, V v) => print('map $k $v');

  core.int get length => 78;

  core.bool containsKey(Object? k) => true;
}

class Set {
  core.bool contains(Object? k) => true;

  core.int get length => 79;
}

class Iterable {}

class Future {
  core.String then(Object f) => 'then';
}

class StringBuffer {
  final core.List<Object?> parts = [];

  void write(Object? x) => parts.add('<$x>');

  @override
  core.String toString() => parts.join();
}

class Duration {
  core.int get inDays => 5;
}

class Symbol {}

class Type {}

class Error {
  core.String get stackTrace => 'none';
}

core.bool same(String a, String b) => a == b;
core.bool differs(String a, String b) => a != b;
core.bool maybe(String? a, String? b) => a == b;

void main() {
  final a = String(1), b = String(1), c = String(2);
  print([a == b, a != b, a == c, a != c]);
  print([same(a, b), same(a, c), differs(a, b), differs(a, c)]);
  print([maybe(a, b), maybe(null, b), maybe(a, null), maybe(null, null)]);
  print([a + b, a + 'x', a * 3, a[4], a.length, a.isEmpty, c.isEmpty]);
  print([(c - a).v, a.compareTo(c), a.hashCode]);
  print(['$a', a.toString(), 'x' + a.toString(), 'x$a']);
  final i = int(4), j = int(5);
  print([i == j, i != j, i + 1, i < 2, i.isEven, i.hashCode]);
  print([double() / 2, -double(), bool() & true]);
  final l = List<core.int>(6);
  l[1] = 2;
  l.add(3);
  print([l[0], l.length, l.all.first]);
  for (final x in l.all) {
    print(x);
  }
  final m = Map<core.int, core.String>();
  m[1] = 'one';
  print([m[2], m.length, m.containsKey(9)]);
  print([Set().contains(1), Set().length, Future().then(1)]);
  final s = StringBuffer();
  s.write(1);
  s.write('two');
  print([s, s.toString(), Duration().inDays, Error().stackTrace]);
  print([a is String, 'x' is String, a is core.String, 'x' is core.String]);
  print([l is List<core.int>, <core.int>[1] is List<core.int>, m is Map, {} is Map, {1} is Set]);
  switch (a) {
    case String(v: 1):
      print('matched');
    default:
      print('no match');
  }
  final Object o = 'x';
  print(switch (o) { String() => 'mine', core.String() => 'core', _ => 'other' });
  print({a: 1, b: 2, c: 3}.length);
  print({a, b, c}.length);
}
