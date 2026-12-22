// ddc-wrong: dartdevc 3.6.2 does not check the writes of `2.5` to the private field `_n` written `covariant` in `A` and narrowed to `int` by `B` (four lines); the VM and dart2js -O2 throw `TypeError`.
// The setter of a private field whose type uses a type parameter of its class
// (or that is written `covariant`) checks the value, as the VM, the DDC and
// `dart2js -O2` do: a write through a receiver whose static type has other
// type arguments throws `TypeError`. Before, a private field was a plain
// property and the write went through. From `-O3` on `dart2js` drops the check
// (crates/differential/production_levels.tsv). Every form of write is checked
// (compound, `++`, `??=`, `?.`, cascade, through a mixin applied with a fixed
// type argument), in the order receiver, value, check, write, and the value of
// the expression is the assigned one. A local initialized by a generative
// constructor skips the check (its runtime type is its static type), but not
// the implicit downcast of a `dynamic` value; a factory, a redirecting factory,
// a conditional or an extension type's constructor do not make the local
// exact. Writes through an extension's or an extension type's implicit
// receiver are checked; a class implemented outside its prototype chain keeps
// checking accessors, and the checked setter's key cannot collide with a
// member of the program.
import 'l371_lib.dart';

class G<T> {
  T _w;
  late T _l;
  late T _comInit = _w;
  final List<T> _lista = <T>[];
  G(T v) : _w = v {
    _l = v;
  }

  // Through `this`: the value is checked by the cast, the write passes.
  void viaThis(Object o) => _w = o as T;
  T get w => _w;
  T get l => _l;
}

// `covariant` on a private field, narrowed by a subclass.
class A {
  covariant num _n = 0;
  A();
  // Neither a factory nor a redirecting factory makes the local exact: both
  // give a `B` here.
  factory A.fab() => B();
  factory A.red() = B;
}

class B extends A {
  @override
  int _n = 1;
}

// A generic subclass that fixes the type argument.
class Fixa extends G<int> {
  Fixa() : super(7);
}

// A type parameter used only in a function type's parameter: contravariant,
// the field does not check (and must not).
class F<T> {
  void Function(T) _f = (T _) {};
}

// A nullable field for `??=`.
class Opc<T> {
  T? _o;
}

// A mixin with a covariant field, applied with a fixed type argument.
mixin MT<T> {
  T? _m;
  late T _ml;
}

class UsaMT with MT<int> {}

final log = <String>[];
G<Object> rec(G<Object> g) {
  log.add('receptor');
  return g;
}

G<num> recN(G<num> g) {
  log.add('receptor');
  return g;
}

Object val(Object v) {
  log.add('valor');
  return v;
}

// `noSuchMethod` answering a member of an implemented interface with a value
// of the wrong type: the forwarder casts the result to the declared type at
// `-O1`/`-O2`, as the VM and `dart2js -O2` do (`-O3` drops the cast).
class C {
  int _x = 1;
  int get y => 2;
  int m() => 3;
}

class N implements C {
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}

// A class of this library that implements a class with a covariant field and
// has `noSuchMethod`: the write through the supertype calls its forwarder.
class H2<T> {
  T _h;
  H2(T v) : _h = v;
}

class ImplH2 implements H2<int> {
  String visto = '';
  @override
  dynamic noSuchMethod(Invocation i) {
    visto = '${i.memberName} ${i.positionalArguments}';
    return null;
  }
}

// A member of the program named like the checked setter's old key.
class Colide<T> {
  T _c;
  Colide(T v) : _c = v;
  T get c => _c;
  String _c$checkedSet(Object v) => 'metodo $v';
}

// Writes through the implicit receiver of an extension and of an extension
// type: the receiver is not the class's `this`, so the write is checked.
extension Ext on G<Object> {
  void poe(Object o) => _w = o;
}

extension ExtG<T> on G<T> {
  void poeG(T v) => _w = v;
}

extension type XT(G<Object> g) implements G<Object> {
  void poe(Object o) => _w = o;
}

// A covariant `late` field of a class that implements another: a write
// through the implemented class reaches its setter, which checks (it is not
// the `dart.lateFields` helper's, which does not).
class GL<T> {
  late T _l;
}

class XL<T> implements GL<T> {
  @override
  late T _l;
}

// A local initialized by an extension type's constructor is not exact: the
// object is the representation.
extension type XT2.feito(G<Object> g) implements G<Object> {
  XT2(G<Object> x) : g = x;
}

String t(Object? Function() f) {
  try {
    return 'ok ${f()}';
  } on TypeError {
    return 'TypeError';
  } on NoSuchMethodError {
    return 'NoSuchMethodError';
  }
}

void main() {
  G<Object> g = G<int>(1);
  print('privado ${t(() => g._w = 's')}');
  print('late ${t(() => g._l = 's')}');
  print('late com init ${t(() => g._comInit = 's')}');
  print('certo ${t(() => g._w = 2)} ${g.w}');
  print('late certo ${t(() => g._l = 3)} ${g.l}');
  print('this ${t(() {
    g.viaThis(4);
    return g.w;
  })}');
  print('this errado ${t(() {
    g.viaThis('s');
    return g.w;
  })}');
  print('lista ${t(() {
    g._lista.add(5);
    return g._lista;
  })}');
  G<num> fixa = Fixa();
  print('fixa ${t(() => fixa._w = 1.5)}');
  print('fixa certo ${t(() => fixa._w = 8)} ${fixa.w}');
  A a = B();
  print('covariant ${t(() => a._n = 2.5)}');
  print('covariant certo ${t(() => a._n = 3)} ${a._n}');
  F<Object> f = F<int>();
  print('contravariante ${t(() {
    f._f = (Object _) {};
    return 'atribuido';
  })}');
  dynamic d = G<String>('x');
  print('dinamico ${t(() => d._w = 1)}');
  print('dinamico certo ${t(() => d._w = 'y')} ${d.w}');
  // Compound assignment, `++`, `??=`, `?.` and a cascade go through the check.
  G<num> gn = G<int>(1);
  print('composta ${t(() => gn._w += 1.5)} ${gn.w}');
  print('composta certa ${t(() => gn._w += 1)} ${gn.w}');
  print('incremento ${t(() => gn._w++)} ${gn.w} ${t(() => ++gn._w)}');
  Opc<Object> o = Opc<int>();
  print('??= ${t(() => o._o ??= 's')} ${o._o}');
  print('??= certo ${t(() => o._o ??= 4)} ${t(() => o._o ??= 's')}');
  G<Object>? gq = G<int>(1);
  print('?. ${t(() => gq?._w = 's')} ${t(() => gq?._w = 6)}');
  gq = null;
  print('?. nulo ${t(() => gq?._w = 's')}');
  print('cascata ${t(() => g.._w = 's')}');
  print('cascata certa ${t(() => (g.._w = 10).w)}');
  // A mixin applied with `int`.
  MT<Object> mt = UsaMT();
  print('mixin ${t(() => mt._m = 's')} ${t(() => mt._ml = 's')}');
  print('mixin certo ${t(() => mt._m = 1)} ${t(() => mt._ml = 2)}');
  // An exact local still checks a `dynamic` value (implicit downcast).
  final gx = G<int>(1);
  dynamic dv = 's';
  print('local exato ${t(() => gx._w = dv)} ${gx.w}');
  // Order: receiver, value, check, write; the value is the assigned one.
  final ordem = G<int>(1);
  print('ordem ${t(() => rec(ordem)._w = val('s'))} $log ${ordem.w}');
  log.clear();
  print('ordem certa ${t(() => rec(ordem)._w = val(11))} $log ${ordem.w}');
  // A compound write evaluates the receiver once.
  log.clear();
  final gnum = G<int>(1);
  print('ordem composta ${t(() => recN(gnum)._w += 1.5)} $log ${gnum.w}');
  log.clear();
  print('ordem composta certa ${t(() => recN(gnum)._w += 2)} $log ${gnum.w}');
  // Not exact: a factory, a redirecting factory, a conditional.
  final a1 = A.fab();
  print('fábrica ${t(() => a1._n = 2.5)}');
  final a2 = A.red();
  print('redirecionada ${t(() => a2._n = 2.5)}');
  final a3 = DateTime.now().year > 0 ? B() : A();
  print('condicional ${t(() => a3._n = 2.5)}');
  final a4 = A();
  print('exato ${t(() => a4._n = 2.5)} ${a4._n}');
  // Implementers: a forwarder of this library, another library's class.
  H2<Object> ih = ImplH2();
  print('implementa ${t(() => ih._h = 9)} ${(ih as ImplH2).visto}');
  H2<Object> h2 = H2<int>(1);
  print('implementada ${t(() => h2._h = 's')} ${t(() => h2._h = 2)}');
  G<Object> outra = Outra<int>();
  print('outra biblioteca ${t(() => outra._w = 1)}');
  // The old key's name taken by a method of the program.
  Colide<Object> col = Colide<int>(1);
  print('colide ${t(() => col._c = 's')} ${t(() => col._c = 2)} ${col.c}');
  print('colide metodo ${t(() => col._c$checkedSet(3))}');
  // Extension and extension type receivers.
  G<Object> ge = G<int>(1);
  print('extensao ${t(() => ge.poe('s'))} ${t(() => ge.poe(3))} ${ge.w}');
  print('extensao generica ${t(() => ExtG<Object>(ge).poeG('s'))} ${ge.w}');
  final xt = XT(G<int>(1));
  print('tipo de extensao ${t(() => xt.poe('s'))} ${t(() => xt.poe(4))} ${xt.w}');
  final xt2 = XT2(G<int>(1));
  print('construtor de tipo de extensao ${t(() => xt2._w = 's')} ${xt2.w}');
  GL<Object> gl = XL<int>();
  print('late implementado ${t(() => gl._l = 's')} ${t(() => gl._l = 1)}');
  C c = N();
  print('nsm campo ${t(() => c._x)}');
  print('nsm getter ${t(() => c.y)}');
  print('nsm metodo ${t(() => c.m())}');
}
