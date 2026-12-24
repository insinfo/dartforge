// An optional `super.x` without a default value has that of the constructor of
// the superclass, in the constructor itself too, when its type takes the value.
import 'base.dart';
import 'chain.dart' show chains;
import 'values_below.dart' show values;

// This name is not the one that the default values of `Base` mean.
const String _hidden = 'main';

class Direct extends Base {
  final Object? own;
  const Direct([super.a, super.b, super.c]) : own = a;
}

class DirectNamed extends Base {
  final Object? own;
  const DirectNamed({super.a, super.b, super.c})
      : own = b,
        super.named();
}

class Fewer extends Direct {
  final Object? mine;
  const Fewer([super.a]) : mine = a;
  const Fewer.own([super.a = _hidden]) : mine = a;
}

class Fewest extends Fewer {
  Object? inBody;
  Fewest([super.a]) {
    inBody = a;
  }
}

class NamedChain extends DirectNamed {
  const NamedChain({super.c, super.a});
}

class Limit extends Base {
  const Limit([super.a, super.b]) : super.limit();
}

class Short extends Base {
  Short([super.x]) : super.short();
  Short.again([Object? y = 'y']) : this(y);
}

// The arguments written and those of the parameters.
class Mixed extends Base {
  Mixed(super.a, {super.c}) : super.mixed(b: 'given');
}

class MixedAll extends Base {
  MixedAll(super.a, {super.b, super.c}) : super.mixed();
}

class NamedSome extends Base {
  NamedSome({super.b}) : super.named(a: 'explicit');
}

class Required extends Base {
  Required({required super.a, super.b = 'mine'}) : super.named();
}

class Order {
  final List<Object?> all;
  Order(int a, int b, {int c = 3, int d = 4, int? e}) : all = [a, b, c, d, e];
}

class OrderBelow extends Order {
  OrderBelow(super.a, super.b, {super.d, super.e}) : super(c: 30);
}

class OrderPart extends Order {
  OrderPart(super.a, super.b, {super.e, super.c});
}

// The value must have a type that the parameter takes.
class Wide {
  final Object? o;
  final num n;
  const Wide([this.o = 'txt', this.n = 1]);
  const Wide.named({this.o = 'txt', this.n = 1.5});
}

class Narrow extends Wide {
  const Narrow([int? super.o, int super.n]);
  const Narrow.named({int? super.o, super.n}) : super.named();
}

class NarrowBelow extends Narrow {
  const NarrowBelow([super.o]);
}

const num seven = 7;

class Static {
  final num? s;
  const Static([this.s = seven]);
}

class StaticBelow extends Static {
  // The static type of the value counts: `num`.
  StaticBelow([int? super.s]);
}

mixin Greets {
  String greet() => 'hello';
}

class Applied = Base with Greets;

class AppliedTwice = Applied with Other;

mixin Other {
  String other() => 'other';
}

class OverAlias extends Applied {
  OverAlias([super.a, super.b]);
  OverAlias.named({super.b}) : super.named();
}

class OverAliases extends AppliedTwice {
  final Object? own;
  OverAliases([super.a]) : own = a;
}

class ConstOverAlias extends Applied {
  final Object? own;
  const ConstOverAlias([super.a, super.b]) : own = b;
  const ConstOverAlias.named({super.b, super.a})
      : own = a,
        super.named();
}

class WithMixin extends Base with Greets {
  WithMixin([super.a]);
}

class Generic<T> {
  final List<T> items;
  final T? one;
  final Map<String, List<T>> map;
  const Generic([this.items = const [], this.one, this.map = const {}]);
}

class GenericBelow<S> extends Generic<S> {
  const GenericBelow([super.items, super.one, super.map]);
}

class GenericInt extends Generic<int> {
  const GenericInt([super.items, super.one]);
}

class Doubles {
  final double d;
  final int Function(int) f;
  const Doubles([this.d = 1, this.f = twice]);
}

int twice(int x) => x * 2;

class DoublesBelow extends Doubles {
  const DoublesBelow([super.d, super.f]);
}

class Assigned extends Base {
  Object? seen;
  Assigned([super.a, super.b])
      : seen = [
          for (final x in [a]) x
        ];
}

// Of a class of the SDK.
class OwnFormat extends FormatException {
  final Object text;
  OwnFormat([super.message, super.source]) : text = [message];
}

void show(Base x) => print('${x.runtimeType} ${x.a} ${x.b} ${x.c}');

void main() {
  chains();
  values();
  for (final x in <Base>[
    Direct(),
    Direct(1),
    Direct(null),
    Direct(1, 2),
    Direct(1, 2, 3),
    DirectNamed(),
    DirectNamed(b: null),
    DirectNamed(c: 1, a: 2),
    Fewer(),
    Fewer(5),
    Fewer.own(),
    Fewest(),
    Fewest(null),
    NamedChain(),
    NamedChain(a: 'x'),
    Limit(),
    Limit(1),
    Short(),
    Short(3),
    Short.again(),
    Mixed(1),
    Mixed(1, c: 2),
    Mixed(1, c: null),
    MixedAll(1),
    MixedAll(1, b: 2),
    NamedSome(),
    NamedSome(b: 4),
    Required(a: 1),
    OverAlias(),
    OverAlias(1),
    OverAlias.named(),
    OverAliases(),
    WithMixin(),
    WithMixin(2),
  ]) {
    show(x);
  }
  print('${Direct().own} ${Direct(4).own} ${DirectNamed().own}');
  print('${Fewer().mine} ${Fewer().own} ${Fewer.own().mine}');
  print('${Fewest().inBody} ${Fewest(1).inBody} ${OverAliases().own}');
  print('${Assigned().seen} ${Assigned('s').seen}');
  print(OrderBelow(1, 2).all);
  print(OrderBelow(1, 2, d: 5, e: 6).all);
  print(OrderPart(1, 2).all);
  print(OrderPart(1, 2, c: 9).all);
  for (final x in [Narrow(), Narrow(3, 4), Narrow.named(), NarrowBelow()]) {
    print('${x.o} ${x.n}');
  }
  print('${StaticBelow().s} ${StaticBelow(2).s}');

  print('${OwnFormat().message.isEmpty} ${OwnFormat().text} ${OwnFormat('a')}');

  final g = GenericBelow<String>();
  print('${g.items} ${g.items is List<String>} ${g.one} ${g.map}');
  print('${GenericInt().items} ${GenericInt([1]).items} ${GenericInt().one}');
  print('${DoublesBelow().d / 2} ${DoublesBelow().f(4)}');

  final Base Function([Object?, Object?, Object?]) make = Direct.new;
  show(make());
  show(make('t'));
  final makeNamed = NamedChain.new;
  show(makeNamed());

  print(identical(const Direct(), const Direct(null)));
  print(identical(const Fewer(), const Fewer('hidden')));
  print(identical(const Limit(), const Limit(12, -12)));
  print(identical(const NamedChain(), const NamedChain(c: null)));
  print(identical(const Limit(), const Limit(11)));
  print(identical(const ConstOverAlias(), const ConstOverAlias('hidden')));
  print(const ConstOverAlias().own);
  print(const ConstOverAlias.named().own);
  print(ConstOverAlias(1).greet());
  show(ConstOverAlias());
  show(const ConstOverAlias.named(b: 1));
  show(const Direct());
  show(const Fewer());
  show(const NamedChain());
  print('${const Fewer().mine} ${const Fewer().own}');
}
