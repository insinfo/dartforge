// ddc-wrong: dartdevc 3.6.2 finds no 'x=' for a dynamic write when the runtime class overrides the field with a final field (NoSuchMethodError); the VM and dart2js call the inherited setter.
// A final field that overrides an assignable member has no setter of its own:
// a write calls the inherited setter, also through `dynamic`. The field's
// signature entry says `isFinal`, and the runtime's dynamic write (`dput`)
// reads the setter entries before the field entries: without an entry under
// the inherited setter's type, `dynamic b = B(); b.x = 5` was a
// NoSuchMethodError at every level.

import 'l375_lib.dart';

class A {
  int x = 1;
}

class B extends A {
  @override
  final int x = 2;
  int get superX => super.x;
}

mixin M {
  int y = 10;
}

class C with M {
  @override
  final int y = 20;
  int get superY => super.y;
}

class G<T> {
  T? g;
}

class H extends G<int> {
  @override
  final int g = 7;
  int? get superG => super.g;
}

// The entry has the inherited setter's type, not the final field's: a `num`
// goes through to the setter of `N`.
class N {
  num n = 0;
}

class O extends N {
  @override
  final int n = 1;
  num get superN => super.n;
}

// Two mixins: the last one's setter wins.
mixin M1 {
  int z = 0;
}

mixin M2 {
  num _z = 0;
  num get rawZ => _z;
  int get z => _z.toInt();
  set z(num v) => _z = v;
}

class Z with M1, M2 {
  @override
  final int z = 5;
  num get superZ => super.rawZ;
}

// A `late final` above: the first write goes through, the second throws.
class L {
  late final int l;
}

class L2 extends L {
  @override
  final int l = 3;
  int get superL => super.l;
}

// The class declares its own setter: that one is called.
class S extends A {
  @override
  final int x = 9;
  @override
  set x(int v) => print('S.x= $v');
}

// A generic subclass: the type comes from the instance.
class P<U> extends G<List<U>> {
  @override
  final List<U> g = <U>[];
  List<U>? get superG => super.g;
}

// No setter above: the write still fails.
class Q {
  int get q => 0;
}

class R extends Q {
  @override
  final int q = 1;
}

// noSuchMethod is not reached when a setter is inherited.
class W extends A {
  @override
  final int x = 4;
  int get superX => super.x;
  @override
  dynamic noSuchMethod(Invocation i) {
    print('nsm ${i.memberName}');
    return null;
  }
}

// The setter is the concrete one that `super.x = v` reaches, in the order
// of the prototype chain: a superclass's mixin before the superclass itself.
class Sup {
  int sx = 0;
}

mixin SetNum {
  num sv = 0;
  int get sx => sv.toInt();
  set sx(num v) => sv = v;
}

class SupMix extends Sup with SetNum {}

class SubMix extends SupMix {
  @override
  final int sx = 9;
  num get raw => sv;
}

// An interface setter or an abstract one, narrower, does not hide the
// concrete `num` setter further up.
abstract class SetInt {
  set sx(int v);
}

class ViaIface extends SupMix implements SetInt {}

class SubIface extends ViaIface {
  @override
  final int sx = 5;
  num get raw => sv;
}

abstract class AbstractInt extends SupMix {
  @override
  set sx(covariant int v);
}

class SubAbstract extends AbstractInt {
  @override
  final int sx = 4;
  num get raw => sv;
}

// A `late final` field with an initializer has no setter: above one the
// write goes on to the setter further up; with none above, it fails.
class LateInit extends SupMix {
  @override
  late final int sx = 5;
}

class SubLateInit extends LateInit {
  @override
  final int sx = 6;
  num get raw => sv;
}

class OnlyLateInit {
  late final int k = 5;
}

class SubOnlyLateInit extends OnlyLateInit {
  @override
  final int k = 9;
}

// The final field declared by the mixin itself, applied over a setter.
class Store {
  num _v = 0;
  num get v => _v;
  set v(num n) => _v = n;
  num get raw => _v;
}

mixin FinalOver on Store {
  @override
  final int v = 2;
}

class Applied extends Store with FinalOver {}

// The mixin declares the final field and its own setter: that setter is
// the one called, with its own type.
class IntField {
  int w = 0;
}

mixin FinalAndSetter on IntField {
  @override
  final int w = 1;
  num ws = 0;
  @override
  set w(num v) => ws = v;
}

class WithFinalAndSetter extends IntField with FinalAndSetter {}

// A private final field over the private field of another library: a
// different member, so no setter is inherited.
mixin PrivateFinal {
  final int _z = 3;
  int get mz => _z;
}

class OverLibStore extends LibStore with PrivateFinal {}

class OverLibA extends LibA {
  final int _x = 2;
  int get bx => _x;
}

class OverLibA2 extends OverLibA {
  @override
  final int _x = 3;
}

// A final field of a mixin over a setter of the same library, followed by a
// mixin of another library with a getter of the same private name.
class QStore {
  num _q = 0;
  num get sq => _q;
}

mixin FinalQ on QStore {
  @override
  final int _q = 3;
  int get mq => _q;
}

class QThenLib extends QStore with FinalQ, LibQ {}

class OverLibSetter extends LibSetter {
  final int _p = 9;
  int get rp => _p;
}

class Late {
  static String of(Object e) => e is NoSuchMethodError
      ? 'NoSuchMethodError'
      : e is TypeError
          ? 'TypeError'
          : '$e'.contains('LateInitialization')
              ? 'LateError'
              : 'other';
}

void t(String label, void Function() f) {
  try {
    f();
    print('$label ok');
  } catch (e) {
    print('$label ${Late.of(e)}');
  }
}

int sx(Object o) => o is W ? o.superX : (o as B).superX;
int sy(Object o) => (o as C).superY;
int? sg(Object o) => (o as H).superG;
num sn(Object o) => (o as O).superN;
num sz(Object o) => (o as Z).superZ;
int sl(Object o) => (o as L2).superL;
List<int>? sp(Object o) => (o as P<int>).superG;

void main() {
  dynamic b = B();
  t('b', () => b.x = 5);
  print('${b.x} ${sx(b)}');
  dynamic c = C();
  t('c', () => c.y = 50);
  print('${c.y} ${sy(c)}');
  dynamic h = H();
  t('h', () => h.g = 70);
  print('${h.g} ${sg(h)}');
  t('h null', () => h.g = null);
  print('${h.g} ${sg(h)}');
  dynamic o = O();
  t('o', () => o.n = 1.5);
  print('${o.n} ${sn(o)}');
  dynamic z = Z();
  t('z', () => z.z = 2.5);
  print('${z.z} ${sz(z)}');
  dynamic l = L2();
  t('l1', () => l.l = 6);
  t('l2', () => l.l = 7);
  print('${l.l} ${sl(l)}');
  dynamic s = S();
  t('s', () => s.x = 8);
  print(s.x);
  dynamic p = P<int>();
  t('p', () => p.g = [1, 2]);
  print('${p.g} ${sp(p)}');
  dynamic r = R();
  t('r', () => r.q = 2);
  print(r.q);
  dynamic w = W();
  t('w', () => w.x = 11);
  print('${w.x} ${sx(w)}');
  dynamic sm = SubMix();
  t('cadeia com mixin', () => sm.sx = 1.5);
  print('${sm.sx} ${(sm as SubMix).raw}');
  dynamic si = SubIface();
  t('interface acima', () => si.sx = 2.5);
  print('${si.sx} ${(si as SubIface).raw}');
  dynamic sa = SubAbstract();
  t('abstrato acima', () => sa.sx = 3.5);
  print('${sa.sx} ${(sa as SubAbstract).raw}');
  dynamic sli = SubLateInit();
  t('late final com inicializador', () => sli.sx = 4.5);
  print('${sli.sx} ${(sli as SubLateInit).raw}');
  dynamic so = SubOnlyLateInit();
  t('so late final com inicializador', () => so.k = 1);
  print(so.k);
  dynamic ap = Applied();
  t('final do mixin', () => ap.v = 13.5);
  print('${ap.v} ${(ap as Applied).raw}');
  dynamic fs = WithFinalAndSetter();
  t('mixin com final e setter', () => fs.w = 1.5);
  print('${fs.w} ${(fs as WithFinalAndSetter).ws}');
  dynamic ol = OverLibStore();
  t('privado sobre outra biblioteca', () => ol._z = 1);
  print('${ol.mz} ${ol.lz}');
  dynamic oa = OverLibA();
  t('privado virtual sobre outra biblioteca', () => oa._x = 5);
  print('${oa.bx} ${oa.ax}');
  t('escrita da outra biblioteca', () => writeX(oa, 6));
  print('${oa.bx} ${oa.ax}');
  dynamic oa2 = OverLibA2();
  t('subclasse', () => oa2._x = 7);
  print('${oa2.bx} ${oa2.ax}');
  dynamic os = OverLibSetter();
  t('setter privado de outra biblioteca', () => os._p = 1.5);
  print('${os.rp} ${os.ls}');
  dynamic ql = QThenLib();
  t('final do mixin antes de mixin de outra biblioteca', () => ql._q = 1.5);
  t('final do mixin antes de mixin de outra biblioteca, String', () => ql._q = 's');
  print('${ql.mq} ${ql.sq} ${ql.lq}');
  // Through the supertype too.
  A a = B();
  a.x = 12;
  print('${a.x} ${sx(a)}');
}
