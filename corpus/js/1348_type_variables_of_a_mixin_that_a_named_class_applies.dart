// The initializer of a field of a mixin reads the type variables of the mixin, not those
// with the same name or in the same place where the object is made: `class A = Base with
// M<int>;` has no constructor of its own, and who writes `A()` initializes its fields.
class Box<E> {
  Type get type => E;
  bool holds(Object? o) => o is E;
}

class Base {
  Base();
}

class Generic<S> {
  Generic();
  final Type s = S;
  final Box<S> sBox = Box();
}

mixin M<T> {
  final Type t = T;
  final Box<T> inferred = Box();
  final written = Box<T>();
  final Object Function() made = () => [Box<T>().type, T];
  final bool Function(Object?) test = (o) => o is T;
  final T? Function(Object?) cast = (o) => o as T?;
  late final Type lateType = T;
  List<Object?> get all => [
        t, inferred.type, written.type, made(), test(1), test('s'), //
        inferred.holds(1), lateType,
      ];
}

mixin Two<A, B> on M<A> {
  final pair = [A, B];
  final Type second = B;
}

class A = Base with M<int>;
class A2<U> = Generic<U> with M<U?>;

class A3 extends A {
  A3();
  final int z = 1;
}

class A4<V> extends Base with M<V> {}

class A5<T> extends A2<T> {
  A5();
  final Type own = T;
}

class A6<X, Y> = Base with M<Y>, Two<Y, X>;

void all<T>() {
  print(A().all);
  print(A2<num>().all);
  print(A2<T>().all);
  print([A2<T>().s, A2<T>().sBox.type]);
  print(A4<T>().all);
  print([A5<T>().all, A5<T>().own, A5<T>().s]);
  final six = A6<T, num>();
  print([six.all, six.pair, six.second]);
}

class G<T> {
  G._();
  factory G() {
    all<T>();
    print([A().all, A2<T>().all, A6<T, int>().pair]);
    return G._();
  }
  void method<X>() => print([A().all, A2<T>().all, A2<X>().all]);
  static void of<T>() => print([A().all, A2<T>().all]);
}

extension E<T> on Box<T> {
  void inExtension() => print([A().all, A2<T>().all, A6<T, int>().pair]);
}

extension type W<T>(T it) {
  void inExtensionType() => print([A().all, A2<T>().all, A6<T, int>().pair]);
}

Future<void> suspended<T>() async {
  await null;
  print([A().all, A2<T>().all]);
}

Iterable<Object?> generated<T>() sync* {
  yield A().all;
  yield A2<T>().all;
}

void main() async {
  all<String>();
  G<String>().method<bool>();
  G.of<String>();
  Box<String>().inExtension();
  W<String>('').inExtensionType();
  <T>() {
    print([A().all, A2<T>().all]);
    void local<X>() => print([A().all, A2<X>().all, A2<T>().all]);
    local<bool>();
  }<String>();
  await suspended<String>();
  print(generated<String>().toList());
  print([A().all, A3().all]);
  print([A().cast(1), A().cast(null)]);
}
