// JS126. A class that inherits a method under an interface that makes a
// parameter covariant has a method of its own, which tests the value when the
// interface has the word `covariant`, at every level (-O3 and -O4 drop only the
// test that comes from the type parameters of a class), and whose parameter is
// an `Object?` in the type of the tear-off.
class A {}

class B extends A {}

String t(void Function() f) {
  try {
    f();
    return 'ok';
  } on TypeError {
    return 'TypeError';
  }
}

// `covariant` only in the interface.
class C {
  void f(B x) {}
  void opt([B? x]) {}
}

abstract class I {
  void f(covariant A x);
  void opt([covariant A? x]);
}

class D extends C implements I {}

// Generic covariance only in the interface.
class N {
  void f(num x) {}
}

abstract class K<T> {
  void f(T x);
}

class Z extends N implements K<num> {}

// The same with a mixin.
mixin M {
  void f(num x) {}
}

class Y with M implements K<num> {}

// The implementation is generic, the interface makes it covariant.
class G<T> {
  void f(T x) {}
}

abstract class IG {
  void f(covariant Object x);
}

class H extends G<B> implements IG {}

// An abstract declaration narrows a parameter of the superclass.
class P {
  void n({num x = 0}) {}
  void m(num x) {}
}

abstract class Q extends P {
  void n({covariant int x});
  void m(covariant int x);
}

class R extends Q {}

class S extends R {}

void main() {
  I i = D();
  IG h = H();
  print('covariant in the interface');
  print(t(() => i.f(A())));
  print(t(() => i.opt(A())));
  print(t(() => i.opt()));
  print(t(() => (i as C).f(B())));
  print(i.f is void Function(Object));
  print(i.opt is void Function([Object?]));
  print('generic in the interface');
  print(Z().f is void Function(Object));
  print('mixin');
  print(Y().f is void Function(Object));
  print('generic implementation');
  print(t(() => h.f('a')));
  print(h.f is void Function(Object));
  print('named, and a class below');
  for (final P p in [R(), S()]) {
    p.n(x: 1.5);
    print(p.n is void Function({Object x}));
    print(p.m is void Function(Object));
  }
}
