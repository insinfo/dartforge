// ddc-wrong: dartdevc 3.6.2 finds no '_a=' for a dynamic write when the runtime class overrides the private field with a final field (NoSuchMethodError); the VM and dart2js call the inherited setter.
// A final field that overrides a field of a superclass or of a mixin has no
// setter of its own: a write through the supertype (`a._x = v`) calls the
// inherited setter, which stores into the superclass's field, and a read of
// `this._x` still gives the final field. The forwarding setter of a private
// field wrote this class's own storage instead (`super[<own storage>] = v`):
// the final field changed and the superclass's field did not, at every level.

class A {
  int _a;
  int pub;
  A(this._a, this.pub);
  int get aRead => _a;
  int get aSuper => pub;
}

class B extends A {
  @override
  final int _a;
  @override
  final int pub;
  B(int x, this._a, this.pub) : super(x, x);
  int get superA => super._a;
  int get superPub => super.pub;
}

// One more level: the write goes to `A`'s setter through `C`.
class C extends B {
  C() : super(10, 20, 30);
}

// Generic.
class G<T> {
  T _g;
  G(this._g);
}

class H<T> extends G<T> {
  @override
  final T _g;
  H(T x, this._g) : super(x);
  T get superG => super._g;
}

// A field of a mixin overridden by a final field.
mixin M {
  int _m = 1;
  int get mRead => _m;
}

class ComM with M {
  @override
  final int _m = 3;
  int get superM => super._m;
}

// A `late final` that overrides a field.
class L extends A {
  @override
  late final int _a = 7;
  L() : super(1, 1);
  int get superA => super._a;
}

// A field whose writes are all fresh list literals in the class, overridden
// by a final field: the forwarded write stores another kind of list into the
// superclass's field.
class Lista {
  List<int> _l = [];
  Lista() {
    _l = [1, 2];
  }
  int get n => _l.length;
}

class ListaFinal extends Lista {
  @override
  final List<int> _l = [9];
  List<int> get superL => super._l;
}

// A `late final` set by the constructor, overridden by a final field: the
// forwarded write is its second write, which throws.
class Uma {
  late final int _u;
  Uma() {
    _u = 1;
  }
}

class UmaFinal extends Uma {
  @override
  final int _u = 2;
  int get superU => super._u;
}

// Under `late:trust` (the plain-property form of 16.19 when nobody
// overrides): overridden, the field keeps its accessors.
@pragma('dart2js:late:trust')
class Confiada {
  late int _t;
  Confiada() {
    _t = 1;
  }
}

class ConfiadaFinal extends Confiada {
  @override
  final int _t = 2;
  int get superT => super._t;
}

// A class without the field between the two, a mixin between the two and a
// generic superclass.
class Meio extends A {
  Meio(int x) : super(x, x);
}

mixin Nada {}

class Fundo extends Meio with Nada {
  @override
  final int _a = 40;
  Fundo() : super(30);
  int get superA => super._a;
}

// An abstract field above the field: the chain is abstract `_z`, the field,
// the final field.
abstract class Abs {
  abstract int _z;
  int get zRead => _z;
}

class Conc extends Abs {
  @override
  int _z = 1;
}

class ConcFinal extends Conc {
  @override
  final int _z = 2;
  int get superZ => super._z;
}

// A final field over an abstract field: its forwarding setter has no setter
// above to reach; each concrete subclass has its own (explicit or a
// `noSuchMethod` forwarder), which takes precedence.
abstract class SoAbs {
  abstract int _w;
}

abstract class FinalSobreAbs extends SoAbs {
  @override
  final int _w = 1;
}

class ComSetter extends FinalSobreAbs {
  int escrito = 0;
  @override
  set _w(int v) => escrito = v;
}

class ComNsm extends FinalSobreAbs {
  String visto = '';
  @override
  dynamic noSuchMethod(Invocation i) {
    visto = '${i.isSetter} ${i.positionalArguments}';
    return null;
  }
}

String erro(Object? Function() f) {
  try {
    return '${f()}';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on Error catch (e) {
    return '$e'.contains('LateInitialization') ? 'LateError' : 'Error';
  }
}

void main() {
  A b = B(1, 2, 3);
  b._a = 5;
  b.pub = 6;
  final bb = b as B;
  print('${b._a} ${bb.superA} ${b.aRead} ${b.pub} ${bb.superPub} ${b.aSuper}');

  A c = C();
  c._a = 11;
  print('${c._a} ${(c as C).superA} ${c.aRead}');

  G<int> h = H<int>(1, 2);
  h._g = 5;
  print('${h._g} ${(h as H<int>).superG}');

  M m = ComM();
  m._m = 9;
  print('${m._m} ${(m as ComM).superM} ${m.mRead}');

  A l = L();
  l._a = 8;
  print('${l._a} ${(l as L).superA}');

  dynamic d = B(1, 2, 3);
  d._a = 12;
  print('${d._a} ${d.superA}');

  Lista lf = ListaFinal();
  lf._l = List.unmodifiable([5, 6, 7]);
  final lff = lf as ListaFinal;
  print('${lf._l} ${lf.n} ${lff.superL} ${erro(() => lff.superL.add(1))}');

  Uma u = UmaFinal();
  print('${u._u} ${(u as UmaFinal).superU} ${erro(() => u._u = 5)}');
  print('${u._u} ${u.superU}');

  Confiada cf = ConfiadaFinal();
  cf._t = 6;
  print('${cf._t} ${(cf as ConfiadaFinal).superT}');

  A f = Fundo();
  f._a = 33;
  print('${f._a} ${(f as Fundo).superA} ${f.aRead}');

  // The static type is the subclass: `_l=` is still `Lista`'s setter.
  final l2 = ListaFinal();
  l2._l = List.unmodifiable([1]);
  print('${l2._l} ${l2.superL} ${erro(() => l2.superL.add(1))}');

  Abs z = ConcFinal();
  z._z = 7;
  print('${z._z} ${(z as ConcFinal).superZ} ${z.zRead}');

  SoAbs w = ComSetter();
  w._w = 4;
  print('${w._w} ${(w as ComSetter).escrito}');
  SoAbs n = ComNsm();
  n._w = 5;
  print('${n._w} ${(n as ComNsm).visto}');
}
