// The primary constructor of an extension type is instantiated where its name is, as any
// other constructor, and not with the value of the whole expression. The function in a
// promoted field is converted where it is read, and the constant of a pattern never is.
extension type E<T>(T value) {}

extension type N<T>.of(T value) {}

extension type const C<T>(T value) {}

typedef Short<T> = E<T>;
typedef G = T Function<T>(T);

T id<T>(T x) => x;
const alias = id;

E<int> make(int x) => E<int>(-x);
N<int> named(int x) => N<int>.of(-x);
C<int> constant(int x) => C<int>(-x);

const C<int> Function(int) chosen = 1 == 1 ? C.new : constant;

void constructors(bool b, E<int> Function(int)? none) {
  E<int> Function(int) f = b ? E.new : make;
  print(f(1).value);
  f = b ? make : E.new;
  print(f(2).value);
  f = b ? Short.new : make;
  print(f(3).value);
  f = switch (b) { true => E.new, false => make };
  print(f(4).value);
  f = none ?? E.new;
  print(f(5).value);
  f = b ? (E.new) : E<int>.new;
  print(f(6).value);
  f = E.new;
  print(f(7).value);
  final N<int> Function(int) n = b ? N.of : named;
  print(n(8).value);
  print(chosen(10).value);
}

class Box {
  final Object _f;
  Box(this._f);

  Object own() {
    if (_f is G) {
      int Function(int) g = _f;
      return g;
    }
    return 'other';
  }
}

Object read(Box b) {
  if (b._f is G) {
    int Function(int) f = b._f;
    return f;
  }
  return 'other';
}

abstract interface class First {
  num Function(int) get f;
}

abstract interface class Second {
  num Function(num) get f;
}

class Both implements First, Second {
  num Function(num) get f => alias;
}

class Generic implements First {
  final G g = alias;
  num Function(int) get f => alias;
}

String name(Object o) => switch (o) {
      First(f: alias) => 'first',
      Second(f: alias) => 'second',
      Generic(g: alias) => 'generic',
      _ => 'none',
    };

String cast(Object o) => switch (o) {
      First(f: const (alias as G)) => 'first',
      Second(f: const (alias as G)) => 'second',
      Generic(g: const (alias as G)) => 'generic',
      _ => 'none',
    };

String branch(Object o) => switch (o) {
      First(f: const (1 == 1 ? alias : alias)) => 'first',
      Second(f: const (1 == 1 ? alias : alias)) => 'second',
      Generic(g: const (1 == 1 ? alias : alias)) => 'generic',
      _ => 'none',
    };

void main() {
  constructors(Object().hashCode >= 0, null);
  final box = Box(id);
  for (final Object f in [box._f, box.own(), read(box)]) {
    print('${f is G} ${f is int Function(int)}');
  }
  for (final o in <Object>[Both(), Generic()]) {
    print('${name(o)} ${cast(o)} ${branch(o)}');
  }
}
