// ddc-wrong: dartdevc 3.6.2 lets `z._a = 5` change the final field of a `mixin class` applied over `A._a`, and lets the `noSuchMethod` setter of an enum's interface change the enum's final field (three lines); the VM and dart2js -O2/-O4 keep the final value.
// A field stored as a plain property under its member's key goes wrong when
// an accessor with the same key is above it in the prototype chain: the
// constructor's store and the writes go through that accessor. Two such
// places were missed: a mixin (or a class used as one) whose field overrides
// a member of the class it is applied to, and an enum's field under an
// accessor of a mixin, of `_Enum` or of a `noSuchMethod` forwarder. Both
// fields are accessor pairs now, at every level. A private field under a
// `noSuchMethod` forwarder of a subclass was one only in production.

class A {
  int _a = 1;
  int _b = 2;
  int get _g => 3;
  int get aRead => _a;
  int get bRead => _b;
  int get gRead => _g;
}

// A class used as a mixin, with a final field over `A._a`.
mixin class MC {
  final int _a = 7;
}

class Z extends A with MC {
  int get superA => super._a;
}

// A mixin with a writable field over `A._b`, and a field over `A`'s getter.
mixin M {
  int _b = 8;
  int _g = 9;
}

class Z2 extends A with M {}

// Two mixins: the second one's final field over the first one's field.
mixin M1 {
  int _c = 10;
  int get cRead => _c;
}

mixin M2 {
  final int _c = 11;
}

class Z3 with M1, M2 {}

// `on A`: the mixin's supertype already declares the member.
mixin MO on A {
  final int _a = 12;
}

class Z4 extends A with MO {}

// Enums under an accessor of a mixin.
mixin MG {
  int get _w => 1;
}

enum Ge with MG {
  c;

  @override
  final int _w = 5;
}

mixin MP {
  int get p => 1;
  set p(int v) {}
}

enum Pe with MP {
  d;

  @override
  final int p = 6;
}

mixin MR {
  int get r => 1;
}

enum Re with MR {
  e;

  @override
  final int r = 7;
}

// Enums under a `noSuchMethod` forwarder.
abstract class HasV {
  int get _v;
  set _v(int x);
}

enum Ve implements HasV {
  a;

  @override
  final int _v = 3;
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

abstract class HasQ {
  int get q;
  set q(int x);
}

enum Qe implements HasQ {
  b;

  @override
  final int q = 4;
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

// A mixin's field over a `noSuchMethod` forwarder of the class it is applied
// to (the member comes from `implements`).
abstract class TemA {
  int get _a;
}

class Encaminha implements TemA {
  @override
  dynamic noSuchMethod(Invocation i) => 42;
}

mixin MF {
  final int _a = 13;
}

class Z5 extends Encaminha with MF {}

// An enum's field under `Object`'s getter.
enum Tipo {
  t;

  @override
  final Type runtimeType = int;
}

// A final field under a `noSuchMethod` setter forwarder of the class that
// extends it or applies the mixin (the setter comes from an interface): the
// constructor's store must not go through the forwarder, in development too.
abstract class SetA {
  set _f(int v);
}

class FinalA {
  final int _f = 1;
  int get fRead => _f;
}

class NsmSub extends FinalA implements SetA {
  @override
  dynamic noSuchMethod(Invocation i) => 42;
}

mixin FinalM {
  final int _f = 7;
  int get mRead => _f;
}

class NsmMix with FinalM implements SetA {
  @override
  dynamic noSuchMethod(Invocation i) => 40;
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return 'erro ${e.runtimeType}';
  }
}

void main() {
  A z = Z();
  z._a = 5;
  print('mixin class ${z._a} ${z.aRead} ${(z as Z).superA}');
  A z2 = Z2();
  print('mixin ${z2._b} ${z2.bRead} ${z2._g} ${z2.gRead}');
  z2._b = 20;
  print('mixin escrito ${z2._b} ${z2.bRead}');
  M1 z3 = Z3();
  z3._c = 30;
  print('dois mixins ${z3._c} ${z3.cRead}');
  A z4 = Z4();
  z4._a = 40;
  print('on ${z4._a} ${z4.aRead}');
  print('enum mixin ${t(() => Ge.c._w)} ${t(() => (Ge.c as MG)._w)}');
  print('enum publico ${t(() => Pe.d.p)} ${t(() => (Pe.d as MP).p)}');
  print('enum so getter ${t(() => Re.e.r)} ${t(() => '${Re.e}')}');
  HasV v = Ve.a;
  print('enum encaminhador ${t(() => v._v)} ${t(() => v._v = 9)} ${t(() => v._v)}');
  HasQ q = Qe.b;
  print('enum encaminhador publico ${t(() => q.q)} ${t(() => q.q = 9)} ${t(() => q.q)}');
  print('${Ge.values} ${Pe.values} ${Ve.values} ${Qe.b.name} ${Qe.b.index}');
  print('mixin sobre encaminhador ${t(() => Z5()._a)} ${t(() => (Z5() as TemA)._a)}');
  print('enum runtimeType ${t(() => Tipo.t.runtimeType)}');
  print('final sob encaminhador ${t(() {
    final z = NsmSub();
    final r = '${z._f} ${z.fRead}';
    (z as SetA)._f = 3;
    return '$r ${z._f} ${z.fRead}';
  })}');
  print('final de mixin sob encaminhador ${t(() {
    final z = NsmMix();
    final r = '${z._f} ${z.mRead}';
    (z as SetA)._f = 3;
    return '$r ${z._f} ${z.mRead}';
  })}');
}
