// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// FE44. A parameter `this.x` with no type of its own takes the type of the
// field, also when nobody wrote that one: it is inferred from the initializer or
// from the member the field overrides. `super.x` takes that of the parameter
// it goes to. A `dynamic` argument is tested against it.
class C {
  final int n;
  const C(this.n);
  @override
  String toString() => 'C$n';
}

class Initialized {
  var c = const C(0);
  var i = 1, d = 1.5;
  Initialized(this.c);
  Initialized.named({this.c = const C(1)});
  Initialized.required({required this.c});
  Initialized.optional([this.c = const C(2)]);
  Initialized.several(this.i, this.d, [this.c = const C(3)]);
  Initialized.redirected(dynamic x) : this(x);
  Initialized.redirectedNamed(dynamic x) : this.named(c: x);
  Initialized.typed(C this.c);
  Initialized.nullable(this.i) : c = C(i);
  factory Initialized.factory(C c) = Initialized;
}

abstract class Interface {
  C get c;
  set written(C value);
}

class FromInterface implements Interface {
  @override
  final c;
  @override
  var written;
  FromInterface(this.c, {this.written = const C(1)});
}

abstract class Base {
  C? get c;
  final C field = const C(0);
}

class FromSuperclass extends Base {
  @override
  final c;
  @override
  final field;
  FromSuperclass(this.c, this.field);
}

mixin Mixed {
  C get c;
}

class FromMixin with Mixed {
  @override
  final c;
  FromMixin(this.c);
}

class Late {
  late var c = const C(0);
  late final untyped;
  Late(this.c);
  Late.untyped(this.untyped);
}

class Untyped {
  final v;
  var w;
  Untyped(this.v, [this.w]);
}

class Constant {
  final c;
  final v;
  const Constant(this.c, [this.v = 1]);
}

class ConstantOverride implements Mixed {
  @override
  final c;
  const ConstantOverride(this.c);
}

enum Kind implements Mixed {
  a(C(1)),
  b(C(2));

  @override
  final c;
  const Kind(this.c);
}

class Generic<T> {
  var list = <T>[];
  Generic(this.list);
}

abstract class GenericInterface<T> {
  T get v;
}

class GenericOverride<T> implements GenericInterface<List<T>> {
  @override
  final v;
  GenericOverride(this.v);
}

class OfOne extends Generic<C> {
  OfOne(super.list);
}

class OfTwo<K> extends Generic<Map<K, C>> {
  OfTwo(super.list);
}

class OfThree extends OfTwo<int> {
  OfThree(super.list);
}

class Super extends Initialized {
  Super(super.c);
  Super.named({super.c}) : super.named();
  Super.other(super.i, super.d) : super.several();
}

class SuperOfSuper extends Super {
  SuperOfSuper(super.c);
  SuperOfSuper.named({super.c}) : super.named();
}

class Alias = Initialized with Nothing;

mixin Nothing {}

// The type of the field needs another constructor.
class First {
  var second = Second(const C(1));
  First(this.second);
}

class Second {
  var c = const C(0);
  Second(this.c);
  @override
  String toString() => 'Second($c)';
}

final inferred = Generic([]);
final before = Holder([]);

class Holder {
  var values = <num>[];
  Holder(this.values);
}

extension type E(C c) {
  E.takes(this.c);
  E.named({required this.c});
  E.redirected(dynamic x) : this.takes(x);
}

extension type G<T>(List<T> v) {
  G.takes(this.v);
}

void t(String name, Object? Function(dynamic) f, dynamic right) {
  final out = <String>[];
  for (final dynamic x in <dynamic>[
    'text',
    <int>[1],
    1,
    1.5,
    null,
    right
  ]) {
    try {
      out.add('${f(x)}');
    } on TypeError {
      out.add('TypeError');
    }
  }
  print('$name: ${out.join(', ')}');
}

void main() {
  const c = C(7);
  t('initializer', (x) => Initialized(x).c.n, c);
  t('named', (x) => Initialized.named(c: x).c.n, c);
  t('required', (x) => Initialized.required(c: x).c.n, c);
  t('optional', (x) => Initialized.optional(x).c.n, c);
  t('int', (x) => Initialized.several(x, 2).i + 1, 7);
  t(
      'double',
      (x) => x == 1 ? 'an int on the web' : Initialized.several(1, x).d + 1,
      7.5);
  t('third', (x) => Initialized.several(1, 2, x).c.n, c);
  t('redirected', (x) => Initialized.redirected(x).c.n, c);
  t('redirected, named', (x) => Initialized.redirectedNamed(x).c.n, c);
  t('written type', (x) => Initialized.typed(x).c.n, c);
  t('used by the initializers', (x) => Initialized.nullable(x).c.n, 7);
  t('factory', (x) => Initialized.factory(x).c.n, c);
  t('interface', (x) => FromInterface(x).c.n, c);
  t('interface, setter', (x) => FromInterface(c, written: x).written.n, c);
  t('superclass, getter', (x) => FromSuperclass(x, c).c?.n, c);
  t('superclass, field', (x) => FromSuperclass(c, x).field.n, c);
  t('mixin', (x) => FromMixin(x).c.n, c);
  t('late', (x) => Late(x).c.n, c);
  t('late, no type', (x) => Late.untyped(x).untyped, c);
  t('no type', (x) => Untyped(x, x).v, c);
  t('constant constructor, no type', (x) => Constant(x).c, c);
  t('constant constructor', (x) => ConstantOverride(x).c.n, c);
  t('generic', (x) => Generic<C>(x).list.length, <C>[c]);

  t('generic, interface', (x) => GenericOverride<C>(x).v.length, <C>[c]);
  t('super', (x) => Super(x).c.n, c);
  t('super, named', (x) => Super.named(c: x).c.n, c);
  t('super, other', (x) => Super.other(x, 1).i + 1, 7);
  t('super of super', (x) => SuperOfSuper(x).c.n, c);
  t('super of super, named', (x) => SuperOfSuper.named(c: x).c.n, c);
  t('super, generic', (x) => OfOne(x).list.length, <C>[c]);
  t('super, generic of generic', (x) => OfThree(x).list.length,
      <Map<int, C>>[]);
  t('mixin application', (x) => Alias(x).c.n, c);
  t('another constructor', (x) => First(x).second.c.n, Second(c));
  t('extension type', (x) => E.takes(x).c.n, c);
  t('extension type, named', (x) => E.named(c: x).c.n, c);
  t('extension type, redirected', (x) => E.redirected(x).c.n, c);
  t('generic extension type', (x) => G<C>.takes(x).v.length, <C>[c]);
  t('tear-off', (x) => (Initialized.new as dynamic)(x).c.n, c);
  t('apply', (x) => Function.apply(Initialized.new, [x]).c.n, c);

  // The type of the constructor.
  print(Initialized.new.runtimeType);
  print(Initialized.named.runtimeType);
  print(Initialized.optional.runtimeType);
  print(Initialized.several.runtimeType);
  print(Initialized.nullable.runtimeType);
  print(FromInterface.new.runtimeType);
  print(FromSuperclass.new.runtimeType);
  print(FromMixin.new.runtimeType);
  print(Late.new.runtimeType);
  print(Late.untyped.runtimeType);
  print(Untyped.new.runtimeType);
  print(Constant.new.runtimeType);
  print(ConstantOverride.new.runtimeType);
  print(Generic<int>.new.runtimeType);
  print(GenericOverride<int>.new.runtimeType);
  print(OfOne.new.runtimeType);
  print(OfTwo<int>.new.runtimeType);
  print(OfThree.new.runtimeType);
  print(Super.named.runtimeType);
  print(SuperOfSuper.new.runtimeType);
  print(SuperOfSuper.named.runtimeType);
  print(Alias.new.runtimeType);
  print(First.new.runtimeType);
  print(E.takes.runtimeType);
  print(G<int>.takes.runtimeType);

  // The argument is inferred with the type of the field.
  print(inferred.runtimeType);
  print(Generic([1]).runtimeType);
  print(before.values.runtimeType);
  print(Holder([]).values.runtimeType);
  print(Initialized.several(1, 2).d == 2.0);
  print(Holder([1, 2.5]).values.runtimeType);
  print(GenericOverride([1]).runtimeType);
  print(Kind.values.map((k) => k.c.n + 1).toList());
  print(const ConstantOverride(C(3)).c.n);
  final C Function(C) f = (x) => Initialized(x).c;
  print(f(c));
}
