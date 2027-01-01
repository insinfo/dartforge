// A write through a superclass or an interface goes to the field of the object's class.
class A {
  int log = 0;
  int get x => -1;
  set x(int v) {
    log = v;
  }

  void implicit(int v) {
    x = v;
  }

  void explicit(int v) {
    this.x = v;
  }

  void compound(int v) {
    x += v;
  }
}

class B extends A {
  @override
  int x = 0;
}

class Late extends A {
  @override
  late int x;
}

class Final extends A {
  @override
  final int x = 7;
}

mixin Field on A {
  @override
  int x = 10;
}

class Mixed extends A with Field {}

class Last extends B {
  @override
  set x(int v) {
    super.x = v * 2;
  }
}

abstract class Interface {
  int get x;
  set x(int v);
}

class ByField implements Interface {
  @override
  int x = 1;
}

class BySetter implements Interface {
  int seen = 0;
  @override
  int get x => seen;
  @override
  set x(int v) {
    seen = v + 100;
  }
}

abstract class Stored {
  int x = 0;
}

class Overrides extends Stored {
  int seen = 0;
  @override
  int get x => seen;
  @override
  set x(int v) {
    seen = v + 1000;
  }
}

class Keeps extends Stored {}

class G<T> {
  T? last;
  T? get x => null;
  set x(T? v) {
    last = v;
  }
}

class GB extends G<num> {
  @override
  covariant int? x;
}

void write(A a) {
  a.x = 42;
  final after = a.x;
  a.x += 1;
  a.implicit(5);
  final implicit = a.x;
  a.explicit(6);
  final explicit = a.x;
  a.compound(2);
  a
    ..x = a.x + 1
    ..log += 1;
  print('${a.runtimeType} ${a.log} $after $implicit $explicit ${a.x}');
}

void interface(Interface i) {
  i.x = 5;
  i.x += 1;
  print('${i.runtimeType} ${i.x}');
}

void stored(Stored s) {
  s.x = 5;
  s.x++;
  print('${s.runtimeType} ${s.x}');
}

void main() {
  for (final a in [A(), B(), Late(), Final(), Mixed(), Last()]) {
    write(a);
  }
  interface(ByField());
  interface(BySetter());
  stored(Keeps());
  stored(Overrides());
  final G<num> g = GB();
  g.x = 3;
  print('${g.last} ${g.x}');
  try {
    g.x = 1.5;
  } on TypeError {
    print('TypeError ${g.x}');
  }
  final G<num> h = G<int>();
  h.x = 4;
  print(h.last);
  doubles();
}

/// The siblings of a class with the field, a setter below it, and `late final`.
class V<T> {
  set x(T? v) {}
}

class W extends V<num> {
  @override
  covariant int? x = 7;
}

class P {
  double sum = 0;
  set x(double v) {
    sum += v;
  }
}

class Q extends P {
  @override
  double x = 0;
}

class R extends P {}

class S extends Q {
  @override
  set x(double v) {
    super.x = v * 2;
  }
}

class L extends P {
  @override
  late final double x;
}

void each(P p) {
  p.x = 1.5;
  p.x = 2.5;
}

void doubles() {
  final b = W();
  V<num> a = b;
  try {
    a.x = 1.5;
  } on TypeError {
    print(b.x);
  }
  a.x = 3;
  print(b.x);
  final p = P(), q = Q(), r = R(), s = S();
  for (final v in [p, q, r, s]) {
    each(v);
  }
  print([p.sum, q.sum, q.x, r.sum, s.sum, s.x]);
  P l = L();
  l.x = 4.5;
  try {
    l.x = 5.5;
  } catch (e) {
    print('second write');
  }
  print((l as L).x);
  below(R());
  below(T());
  view(E(Shown()));
  view(E(Hidden()));
  E(Hidden()).inside(8);
  bounds();
}

/// The static type of the receiver excludes `Q`, but not a class below it.
class T extends R {
  @override
  double x = 0;
}

void below(R r) {
  r.x = 3.5;
  print('${r.sum} ${r is T ? r.x : null}');
}

/// An extension type says nothing about the class of the object.
class Shown {
  int log = 0;
  set x(int v) {
    log = v;
  }
}

class Hidden extends Shown {
  int x = 0;
}

extension type E(Shown s) implements Shown {
  void inside(int v) {
    x = v;
    final s = this.s;
    print('${s.log} ${s is Hidden ? s.x : null}');
  }
}

void view(E e) {
  e.x = 9;
  final s = e.s;
  print('${e.log} ${s is Hidden ? s.x : null}');
}

/// The bound of a type variable, and a promotion, tell the class of the receiver too.
void viaBound<U extends R>(U r) {
  r.x = 1.5;
  r.x = r.sum + 1;
}

void viaPromotion<U>(U r) {
  if (r is R) r.x = 1.5;
}

void viaNullable<U extends R?>(U r) {
  r?.x = 1.5;
}

/// A private name, with a sibling that has the field.
class Hides {
  int seen = 0;
  set _x(int v) {
    seen = v;
  }
}

class HidesField extends Hides {
  @override
  int _x = 0;
}

class HidesNothing extends Hides {}

class HidesBelow extends HidesNothing {
  @override
  int _x = 0;
}

void hidden(Hides h) => h._x = 3;

void hiddenBelow(HidesNothing h) => h._x = 4;

/// The setter of a sibling takes less, by `covariant`.
extension type Label(String value) {}

class Loose {
  set x(Object? v) {}
}

class LooseField extends Loose {
  @override
  Object? x = 'ready';
}

class Strict extends Loose {
  @override
  set x(covariant Label v) {
    print('entered');
  }
}

void loose(Loose l) {
  try {
    l.x = 42;
    print(l is LooseField ? l.x : null);
  } on TypeError {
    print('TypeError');
  }
}

void bounds() {
  final r = R(), t = T();
  viaBound(r);
  viaBound(t);
  viaPromotion(r);
  viaPromotion(t);
  viaNullable(r);
  viaNullable<T?>(null);
  print([r.sum, t.sum, t.x]);
  final f = HidesField(), n = HidesNothing(), b = HidesBelow();
  hidden(f);
  hidden(n);
  hidden(b);
  print([f.seen, f._x, n.seen, b.seen, b._x]);
  hiddenBelow(n);
  hiddenBelow(b);
  print([n.seen, b.seen, b._x]);
  loose(Loose());
  loose(LooseField());
  loose(Strict());
}
