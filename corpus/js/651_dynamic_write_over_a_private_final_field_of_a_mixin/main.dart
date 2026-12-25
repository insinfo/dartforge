// ddc-wrong: dartdevc 3.6.2 does not find the inherited setter for a dynamic write over a private final field of a mixin of another library (NoSuchMethodError), or calls it for the initializer of that field; the VM and dart2js -O2 are right.
// A dynamic write of a private member of another library, when a mixin of that
// library has a final field over an assignable one: the inherited setter.
import 'lib.dart';

class C extends LS with LM {}

class D extends LS with LN {}

class E extends LQ with LO {}

class G extends D with LM {}

class H extends Object with LO {}

class I extends LA with LO {}

class J extends LG<int> with LH<int> {}

class K extends LD with LE {}

class L extends C {
  final int _p = 9;
  int get own => _p;
}

void t(String n, void Function() f, Object? Function() r) {
  try {
    f();
    print('$n ok ${r()}');
  } catch (e) {
    print(
        '$n ${e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NoSuchMethodError' : 'Error'} ${r()}');
  }
}

void main() {
  for (final v in <Object>[1.5, 2]) {
    final c = C();
    t('C $v', () => writeP(c, v), () => '${c.lp} ${c.mp} ${readP(c)}');
    final d = D();
    t('D $v', () => writeP(d, v), () => '${d.lp} ${d.np} ${readP(d)}');
    final e = E();
    t('E $v', () => writeQ(e, v), () => e.oq);
    final g = G();
    t('G $v', () => writeP(g, v), () => '${g.lp} ${g.mp} ${g.np}');
    final h = H();
    t('H $v', () => writeQ(h, v), () => h.oq);
    final i = I();
    t('I $v', () => writeQ(i, v), () => i.oq);
    final l = L();
    t('L $v', () => writeP(l, v), () => '${l.lp} ${l.mp} ${l.own}');
  }
  final j = J();
  t('J', () => writeG(j, 1), () => '${j.lg} ${j.hg}');
  final k = K();
  t('K', () => writeD(k, 1), () => '${k.dd} ${k.de}');
  t('K again', () => writeD(k, 2), () => k.de);
}
