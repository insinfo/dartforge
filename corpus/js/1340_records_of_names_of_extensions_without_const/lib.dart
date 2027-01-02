extension Ext on int {
  static const e = 4;
  static int f(int a) => a;
  static T same<T>(T x) => x;
}

extension type const Gen<T>(T it) {
  const Gen.two(T a, T b) : this(b);
  factory Gen.make(T a) = Gen;
  static int s(int a) => a;
  static T same<T>(T x) => x;
}
extension type const Id(int it) {
  const Id.named(this.it);
  static int s(int a) => a;
}
extension type const Named<T>.wrap(T it) {}

extension on int {
  static int hidden(int a) => a;
  static const constant = 7;
  Object get hiddenPair => (hidden, Id);
  Object get hiddenConstant => (constant, Id);
}

Object unnamed() => 1.hiddenPair;
Object unnamedConstant() => 1.hiddenConstant;

extension Pairs on int {
  static int inside(int a) => a;
  Object get pairs => (inside, Id);
}

class C<T> {
  const C([this.x]);
  const C.named(this.x);
  factory C.red(Object? x) = D<T>;
  final Object? x;
  static T same<T>(T x) => x;
}

class D<T> extends C<T> {
  const D(super.x);
}

mixin M {}
class App<T> = C<T> with M;
typedef AG<T> = Gen<T>;
typedef AI = Gen<int>;
typedef AC<T> = C<T>;
