// Several arguments are wrong, and the error names the first one that is checked. A bound
// that uses a type parameter of the class is checked by the method, after the parameters
// with the keyword `covariant`. A method that a class inherits may have parameters that
// only the interface of that class makes covariant: it checks them in its own order.
abstract class Both<T> {
  void a<S extends T>(covariant String a, T b, int c);
  void n<S extends num>(covariant String a, T b, int c);
  void l<S extends List<T>>(covariant String a, T b, int c);
}

class R<T> implements Both<T> {
  void a<S extends T>(String a, T b, int c) {}
  void n<S extends num>(String a, T b, int c) {}
  void l<S extends List<T>>(String a, T b, int c) {}
}

class F implements Both<double> {
  dynamic noSuchMethod(Invocation i) => null;
}

// The bound of the method does not use the class: that of the interface does.
class Written implements Both<num> {
  void a<S extends num>(String a, num b, int c) {}
  void n<S extends num>(String a, num b, int c) {}
  void l<S extends List<num>>(String a, num b, int c) {}
}

class Up<T> {
  void f<R, S extends T>(covariant num a, T b, [int c = 0]) {}
  void of<S extends T>(S v) {}
  void inside(Up<Object> other) {
    other.of<String>('a');
  }

  String own() {
    of<T>(0 as T);
    this.of<T>(0 as T);
    return 'own';
  }
}

class Down<T> extends Up<List<T>> {
  void f<Q, P extends List<T>>(int a, Object? b, [int c = 0]) {}
}

extension type E<Q>(Up<Object> up) {
  void of<S extends Object>(S v) => up.of<S>(v);
}

extension X on Up<Object> {
  void of2<S extends Object>(S v) => of<S>(v);
  void of3<S extends Object>(S v) => this.of<S>(v);
}

abstract class I<T> {
  dynamic f(covariant num a, T b);
}

abstract class J<T> {
  dynamic f(T a, covariant num b);
}

abstract class S<T> {
  dynamic f(covariant num a, T b);
}

abstract class Three<T> {
  void f(covariant String a, T b, int c);
  void g(covariant String a, T b, [int c]);
  set s(covariant Object v);
  T operator +(T v);
}

mixin M {
  dynamic f(int a, double b) async {}
}

mixin Plain {
  dynamic f(int a, double b) {}
}

class Base {
  dynamic f(int a, double b) async {}
}

class Inherits extends Base implements I<double> {}

class Swapped extends Base implements J<int> {}

class Under extends Inherits {}

class OverS extends S<double> with M {}

class OverPlain extends S<double> with Plain {}

class Beside extends Object with M implements I<double> {}

class Named = Object with M implements I<double>;
class NamedS = S<double> with M;

class UnderNamed extends NamedS {}

class WithM = Object with M;
mixin class Twice = Object with M;

class OverTwice extends S<double> with Twice {}

class BesideTwice extends Object with Twice implements I<double> {}

class Later extends WithM implements I<double> {}

abstract class Redeclared extends Base {
  dynamic f(covariant int a, double b);
}

class Concrete extends Redeclared implements I<double> {}

class Simple {
  void f(String a, double b, int c) {}
  void g(String a, double b, [int c = 1]) {}
  set s(Object v) => print('set $v');
  double operator +(double v) => v;
}

class Made extends Simple implements Three<double> {}

String failing(Object? Function() f) {
  try {
    f();
    return 'ok';
  } on TypeError catch (e) {
    return '$e'.split(' of ').last;
  } on NoSuchMethodError {
    return 'none';
  }
}

void main() {
  for (final dynamic o in [R<double>(), F(), Written()]) {
    for (final torn in [false, true]) {
      final dynamic a = o.a, n = o.n, l = o.l;
      String three<X>(dynamic f, void Function(Object, Object, Object) call) =>
          [
            failing(() => call(1, 'b', 'c')),
            failing(() => call(1, 'b', 2)),
            failing(() => call('a', 'b', 2)),
            failing(() => call('a', 1.5, 2)),
          ].join(' ');
      print(
          'a ${three(a, (x, y, z) => torn ? a<String>(x, y, z) : o.a<String>(x, y, z))}');
      print(
          'a ${three(a, (x, y, z) => torn ? a<double>(x, y, z) : o.a<double>(x, y, z))}');
      print(
          'n ${three(n, (x, y, z) => torn ? n<String>(x, y, z) : o.n<String>(x, y, z))}');
      print(
          'l ${three(l, (x, y, z) => torn ? l<String>(x, y, z) : o.l<String>(x, y, z))}');
      print('l ${three(l, (x, y, z) => torn ? l(x, y, z) : o.l(x, y, z))}');
    }
    final Both<Object> t = o;
    print('typed ${failing(() => t.a<String>('a', 'b', 2))} '
        '${failing(() => t.a<String>('a', 1.5, 2))} '
        '${failing(() => t.l<List<Object>>('a', 1.5, 2))} '
        '${failing(() => t.a('a', 'b', 2))} ${failing(() => t.a<double>('a', 1.5, 2))}');
  }

  final Up<Object> u = Down<int>();
  final dynamic d = u;
  print([
    failing(() => u.f<int, String>(1, 'b')),
    failing(() => u.f<int, String>(1.5, 'b')),
    failing(() => u.f<int, List<int>>(1, 'b')),
    failing(() => d.f<int, String>('a', 'b', 'c')),
    failing(() => d.f<int, String>('a', 'b')),
    failing(() => d.f<int, String>(1, 'b')),
    failing(() => d.f<int, List<int>>(1, 'b')),
    failing(() => d.f<int>(1, 'b')),
  ].join(' '));
  final Up<Object> g = Up<int>();
  final Up<Object>? maybe = DateTime.now().year > 0 ? g : null;
  print([
    failing(() => g.of<String>('a')),
    failing(() => g.of('a')),
    failing(() => g.of(1)),
    failing(() => g..of('a')),
    failing(() => maybe?.of('a')),
    failing(() => E<String>(g).of('a')),
    failing(() => E<String>(g).of(1)),
    failing(() => g.of2('a')),
    failing(() => g.of3('a')),
    failing(() => Up<int>().inside(g)),
    Up<int>().own(),
  ].join(' '));

  for (final dynamic o in [
    Base(), Inherits(), Swapped(), Under(), OverS(), OverPlain(), Beside(),
    Named(), NamedS(), UnderNamed(), Later(), Concrete(), OverTwice(),
    BesideTwice() //
  ]) {
    print('${o.runtimeType} ${failing(() => o.f('x', 'y'))} '
        '${o is I<Object> ? failing(() => o.f(1.5, 'y')) : '-'} '
        '${o is S<Object> ? failing(() => o.f(1.5, 'y')) : '-'}');
  }
  for (final dynamic o in [Simple(), Made()]) {
    print([
      failing(() => o.f(1, 'b', 'c')),
      failing(() => o.f(1, 'b', 2)),
      failing(() => o.f('a', 'b', 'c')),
      failing(() => o.g(1, 'b', 'c')),
      failing(() => o.g(1, 'b')),
      failing(() => o.g('a', 'b', 'c')),
      failing(() => o.g('a', 1.5)),
      failing(() => o.s = null),
      failing(() => o.s = 1),
      failing(() => o + 'b'),
      failing(() => o + 1.5),
      failing(() => o.f(1)),
    ].join(' '));
    if (o is Three<Object>) {
      print([
        failing(() => o.f('a', 'b', 1)),
        failing(() => o.g('a', 'b')),
        failing(() => o.g('a', 1.5, 2)),
        failing(() => o.s = 2),
        failing(() => o + 'b'),
      ].join(' '));
    }
  }
}
