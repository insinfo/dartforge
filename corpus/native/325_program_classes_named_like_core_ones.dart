// A class of the program named `String`, `List`, `Null`… is not the one of
// dart:core.
import 'dart:core' as c;
import 'dart:core' show print, override, bool;

class String {
  final c.int n;
  String(this.n);
  String operator +(c.Object? o) => String(n + 1);
  String operator *(c.int k) => String(n * k);
  c.int get length => 100 + n;
  c.int operator [](c.int i) => i * n;
  @override
  c.String toString() => 'String#$n';
}

class List<T> {
  final T v;
  List(this.v);
  c.int get length => -1;
  T operator [](c.int i) => v;
  void add(T x) => print('add $x to $v');
}

class Map<K, V> {
  c.String operator [](K k) => 'at $k';
  void operator []=(K k, V v) => print('set $k $v');
}

class Null {
  @override
  c.String toString() => 'my Null';
}

class Future<T> {
  final T v;
  Future(this.v);
  R then<R>(R f(T v)) => f(v);
}

class Object {
  @override
  c.bool operator ==(other) => true;
  @override
  c.int get hashCode => 7;
}

c.String kind(c.Object? o) => switch (o) {
      String() => 'mine',
      c.String() => 'core',
      List() => 'my list',
      c.List() => 'core list',
      Null() => 'my null',
      null => 'null',
      _ => 'other',
    };

void main() {
  final s = String(2);
  print(s + 'x');
  print(s * 4);
  print(s.length);
  print(s[5]);
  print('$s' + 'y');
  final l = List<c.int>(8);
  l.add(3);
  print(l[0] + l.length);
  final m = Map<c.int, c.int>();
  m[1] = 2;
  print(m[1]);
  print(Null());
  print(Future(5).then((v) => v + 1));
  print(Object() == String(1));
  for (final o in <c.Object?>[s, 'a', l, [1], Null(), null, 3]) {
    print(kind(o));
  }
}
