// `super` in a mixin that also implements another class: its members are those of the
// types after `on`, whichever of them has the member.
class Marker {
  int get other => 0;
}

class A {
  int operator [](int i) => 42 + i;
  int operator -() => 6;
  int get v => 5;
  int m(int x) => x + 1;
}

abstract interface class Other {
  void operator []=(int i, int v);
  int operator <<(int x);
  set w(int x);
}

mixin M on A, Other implements Marker {
  int now() => super[0] + -super + super.v + super.m(1) + (super << 3);
  void write() {
    super[1] = 2;
    super.w = 3;
  }

  Iterable<int> values() sync* {
    yield super[1];
    yield super.v;
    yield super << 4;
  }
}

class Both extends A implements Other {
  void operator []=(int i, int v) => print('set $i $v');
  int operator <<(int x) => x * 100;
  set w(int x) => print('w $x');
}

class C extends Both with M {
  int get other => 1;
}

// The member of `super` is the one that fits all the types after `on`, whichever comes
// first: its parameters say what a `dynamic` argument is converted to.
class Narrow {
  String f(int x) => 'narrow';
  T same<T>(int x, T y) => y;
  num get n => 1;
  set w(int v) {}
  int operator [](int i) => i;
}

class Wide extends Narrow {
  String f(Object? x) => 'wide $x';
  T same<T>(Object? x, T y) {
    print('same $x');
    return y;
  }

  int get n => 2;
  set w(Object? v) => print('wide w $v');
  int operator [](Object? i) => 7;
}

mixin Above on Narrow, Wide implements Marker {
  String plain(dynamic x) => super.f(x);
  int both(dynamic x) => super.same<int>(x, super.n) + super[x];
  void write(dynamic x) => super.w = x;

  Iterable<Object> values(dynamic x) sync* {
    yield super.f(x);
    yield super[x];
    yield super.same(x, 'y');
  }
}

class AboveWide extends Wide with Above {
  int get other => 2;
}

void main() {
  final c = C();
  print(c.now());
  c.write();
  print(c.values().toList());
  final a = AboveWide();
  print(a.plain('text'));
  print(a.both('text'));
  a.write('text');
  print(a.values('text').toList());
  try {
    print(a.values(null).toList());
  } catch (e) {
    print('thrown');
  }
}
