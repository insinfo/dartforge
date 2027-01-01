// Each extension type here is named only by an alias, so the compiler has to follow the alias to
// keep it in the program: as the target of a redirecting factory (also constant, generic, in a
// chain and from an exporting library), with a static member, with a constructor and as a tear-off.
import 'lib.dart' as far;
import 'linked.dart';

typedef RedirectAlias = Redirect;
typedef GenericAlias<X> = Generic<X, int>;
typedef UnnamedAlias = Unnamed;
typedef StaticAlias = Static;
typedef FieldAlias = Field;
typedef TearAlias = Tear;
typedef CreatedAlias = Created;
typedef ConstantAlias = Constant;
typedef TwiceAlias = AgainAlias;
typedef AgainAlias = Again;
typedef WrittenAlias<X> = Written<X>;
typedef PlainAlias = Plain;
typedef ChainAlias = Chain;

extension type const Source(Object? data) {
  factory Source.named(Object? x) = RedirectAlias.make;
  factory Source.unnamed(Object? x) = UnnamedAlias;
  factory Source.again(Object? x) = TwiceAlias.make;
  factory Source.written(Object? x) = WrittenAlias<int>.make;
  factory Source.chained(Object? x) = ChainAlias.first;
  const factory Source.plain(Object? x) = PlainAlias.only;
}

extension type Written<T>(Object? data) implements Source {
  factory Written.make(Object? x) {
    print('written $T $x');
    return Written(x);
  }
}

extension type const Plain.only(Object? data) implements Source {}

extension type Chain(Object? data) implements Source {
  factory Chain.first(Object? x) = ChainAlias.second;
  factory Chain.second(Object? x) {
    print('chain $x');
    return Chain(x);
  }
}

extension type Redirect(Object? data) implements Source {
  factory Redirect.make(Object? x) {
    print('redirect $x');
    return Redirect(x);
  }
}

extension type Unnamed._(Object? data) implements Source {
  factory Unnamed(Object? x) {
    print('unnamed $x');
    return Unnamed._(x);
  }
}

extension type Again(Object? data) implements Source {
  factory Again.make(Object? x) {
    print('again $x');
    return Again(x);
  }
}

extension type Generic<T, U>(Object? data) {
  factory Generic.make(Object? x) {
    print('$T $U $x');
    return Generic(x);
  }
}

extension type Static(int value) {
  static String name() => 'static';
}

extension type Field(int value) {
  static int count = 1;
  static int get next => ++count;
}

extension type Tear(int value) {
  Tear.plus(int value) : this(value + 1);
  static int add(int a, int b) => a + b;
}

extension type Created(int value) {
  Created.twice(int value) : this(value * 2);
  int get half => value ~/ 2;
}

extension type const Constant(int value) {
  static const Constant one = Constant(1);
}

void main() {
  print(Source.named('a').data);
  print(Source.unnamed('b').data);
  print(Source.again('c').data);
  print(Source.written('d').data);
  print(Source.chained('e').data);
  const plain = Source.plain('f');
  print(plain.data);
  final tear = Source.named;
  print(tear('g').data);
  print(Link.make('h').data);
  print(GenericAlias<String>.make(1).data);
  print(StaticAlias.name());
  print(FieldAlias.count);
  FieldAlias.count = 5;
  print(FieldAlias.next);
  final plus = TearAlias.plus;
  print(plus(1).value);
  final add = TearAlias.add;
  print(add(2, 3));
  print(CreatedAlias.twice(4).half);
  print(const ConstantAlias(1) == ConstantAlias.one);
  print(far.FarAlias.twice(3).value);
  print(far.FarRedirectAlias.make('x').data);
  print(far.FarStaticAlias.name());
  print(far.FarStaticAlias.count + 1);
  print(far.FarClassAlias.name());
  print(far.FarClassAlias.first);
}
