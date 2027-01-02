// A constant constructor whose path comes back to itself, with other arguments, and ends (FE109).
// `dart analyze` refuses each one (RECURSIVE_CONSTANT_CONSTRUCTOR); the compilers only refuse the
// constant that needs an expression still under evaluation, which depends on the order.

class A {
  final bool first;
  final Object? x;
  const A(bool b)
      : first = b,
        x = b ? const A(false) : null;
}

// The default value of a parameter.
class Q {
  final bool b;
  final Object? y;
  const Q(this.b) : y = b ? const P() : null;
}

class P {
  final Object? z;
  const P([this.z = const Q(false)]);
}

// The first initializer of a field.
class F {
  final Object? y;
  const F(bool b) : y = b ? const G() : null;
}

class G {
  final Object? x = const F(false);
  const G();
}

// A mixin application, a type argument and a redirection.
mixin M {}

class H<T> {
  final Object? x;
  const H.n(bool b) : x = b ? const I<int>.n(false) : null;
  const H.to(bool b) : this.n(b);
}

class I<T> = H<T> with M;

// The primary constructor of an extension type.
extension type const E(Object? v) {
  const E.q(bool b) : this(b ? const E.d() : null);
  const E.d([Object? z = const E.q(false)]) : this(z);
}

// The superclass.
class J {
  final Object? j;
  const J(bool b) : j = b ? const K(false) : null;
}

class K extends J {
  const K(super.b);
}

enum Color {
  red(A(true)),
  blue(null);

  final Object? a;
  const Color(this.a);
}

const k = A(true);
const list = [A(true), A(false), k];
@A(true)
void annotated([Object? o = const A(true)]) => print(identical(o, k));

class Inner {
  static const a = A(true);
  final b = const A(true);
}

void main() {
  const local = A(true);
  print(identical(local, k));
  print(identical(list.first, k));
  print(identical(list[1], k.x));
  annotated();
  print(identical(Inner.a, Inner().b));
  print((Color.red.a as A).first);
  print((k.x as A).x);

  const q = Q(true);
  print(((q.y as P).z as Q).y);
  print(identical((q.y as P).z, const Q(false)));

  const f = F(true);
  print(((f.y as G).x as F).y);

  const h = H<String>.to(true);
  print(h.x is I<int>);
  print((h.x as I<int>).x);
  print(identical(h.x, const I<int>.n(false)));

  const E e = E.q(true);
  print(e.v);

  const j = K(true);
  print(identical(j.j, const K(false)));
  print(switch (k) { const A(true) => 'same', _ => 'other' });
}
