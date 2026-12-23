// A private `late` field without an initializer, stored through the
// `dart.lateFields` helper in production, written by a constructor: the
// initializer list, a `this._x` formal, a `super._x` formal and a redirecting
// constructor must store under the helper's key, the one the getter reads.
// A field nobody reads, a field overridden in the library (its own
// accessors, not the helper) and a field that every constructor sets (stored
// as a plain property) are covered too.
import 'l377_lib.dart';

String kind(Object e) => e is TypeError
    ? 'TypeError'
    : e.toString().contains('LateInitializationError')
        ? 'LateError'
        : 'other';

void t(String label, Object? Function() f) {
  try {
    print('$label: ${f()}');
  } catch (e) {
    print('$label: ${kind(e)}');
  }
}

class D {
  late final int _d;
  D(int v) : _d = v;
  D.formal(this._d);
  D.redirect(int v) : this(v + 100);
  D.none();
  int get d => _d;
  void write(int v) => _d = v;
}

class N {
  late int _n;
  N(int v) : _n = v;
  N.formal(this._n);
  N.none();
  int get n => _n;
  void write(int v) => _n = v;
}

class WithInit {
  late int _w = 7;
  WithInit(int v) : _w = v;
  WithInit.keep();
  int get w => _w;
}

class Nullable {
  late final int? _q;
  late int? _r;
  Nullable(int? q, int? r)
      : _q = q,
        _r = r;
  Nullable.formal(this._q, this._r);
  Nullable.none();
  int? get q => _q;
  int? get r => _r;
  void writeQ(int? v) => _q = v;
  void writeR(int? v) => _r = v;
}

class G<T> {
  late final T _g;
  G(T v) : _g = v;
  G.formal(this._g);
  T get g => _g;
  void write(T v) => _g = v;
}

class Base {
  late final int _b;
  Base(this._b);
  Base.list(int v) : _b = v;
  int get b => _b;
  void write(int v) => _b = v;
}

class Sub extends Base {
  Sub(super._b);
  Sub.list(int v) : super.list(v * 2);
}

mixin class MC {
  late final int _m;
  int get m => _m;
  void write(int v) => _m = v;
}

class UsesMC with MC {
  UsesMC(int v) {
    write(v);
  }
}

class Trusted {
  @pragma('dart2js:late:trust')
  late final int _t;
  Trusted(int v) : _t = v;
  Trusted.formal(this._t);
  int get t => _t;
}

// A subclass of the library overrides the fields: the constructors of `Ov`
// write `Ov`'s storage, not the overriding accessors.
class Ov {
  late final int _d;
  late int _n;
  Ov(int v)
      : _d = v,
        _n = v;
  Ov.formal(this._d, this._n);
  int get d => _d;
  int get n => _n;
  void write(int v) => _d = v;
}

class Over extends Ov {
  int log = 0;
  Over(int v) : super(v);
  Over.formal(int v) : super.formal(v, v);
  @override
  int get _d => 1000 + super._d;
  @override
  set _d(int v) {
    log++;
    super._d = v;
  }

  @override
  late int _n = 7;
  int get superN => super._n;
}

class SubLib extends LibD {
  SubLib(int v) : super(v + 1);
  SubLib.formal(int v) : super.formal(v + 2);
}

class Unread {
  late final int _u;
  int seen = 0;
  Unread(int v) : _u = v {
    seen = v;
  }
}

// Every constructor sets the field before the object is seen.
class Once {
  late final int _o;
  Once(int v) : _o = v;
  Once.formal(this._o);
  int get o => _o;
}

void main() {
  t('lista', () => D(1).d);
  t('formal', () => D.formal(2).d);
  t('redirecionado', () => D.redirect(3).d);
  t('sem gravar', () => D.none().d);
  final d = D(4);
  t('segunda gravacao', () {
    d.write(5);
    return d.d;
  });
  t('depois da segunda', () => d.d);
  final dn = D.none();
  t('gravacao depois do construtor', () {
    dn.write(6);
    return dn.d;
  });
  t('terceira', () {
    dn.write(7);
    return dn.d;
  });

  t('nao final lista', () => N(1).n);
  t('nao final formal', () => N.formal(2).n);
  t('nao final sem gravar', () => N.none().n);
  final n = N(3);
  t('nao final regravado', () {
    n.write(4);
    return n.n;
  });

  t('com inicializador lista', () => WithInit(8).w);
  t('com inicializador mantido', () => WithInit.keep().w);

  t('anulavel null', () => '${Nullable(null, null).q} ${Nullable(null, null).r}');
  t('anulavel valor', () => '${Nullable(1, 2).q} ${Nullable(1, 2).r}');
  t('anulavel formal',
      () => '${Nullable.formal(null, 3).q} ${Nullable.formal(null, 3).r}');
  final nb = Nullable(null, null);
  t('anulavel segunda', () {
    nb.writeQ(9);
    return nb.q;
  });
  t('anulavel nao final regravado', () {
    nb.writeR(10);
    return nb.r;
  });
  final nn = Nullable.none();
  t('anulavel sem gravar', () => nn.q);
  t('anulavel gravado null depois', () {
    nn.writeQ(null);
    return nn.q;
  });
  t('anulavel de novo', () {
    nn.writeQ(1);
    return nn.q;
  });

  t('generica', () => G<int>(11).g);
  t('generica formal', () => G<String>.formal('s').g);
  final g = G<int?>(null);
  t('generica null', () => g.g);
  t('generica segunda', () {
    g.write(1);
    return g.g;
  });

  t('super formal', () => Sub(12).b);
  t('super lista', () => Sub.list(13).b);
  final s = Sub(14);
  t('super segunda', () {
    s.write(1);
    return s.b;
  });

  t('mixin class', () => UsesMC(15).m);
  final mc = MC();
  t('mixin class direta', () {
    mc.write(16);
    return mc.m;
  });
  t('mixin class segunda', () {
    mc.write(17);
    return mc.m;
  });

  t('trusted', () => Trusted(18).t);
  t('trusted formal', () => Trusted.formal(19).t);

  t('uma vez', () => Once(20).o);
  t('uma vez formal', () => Once.formal(21).o);

  t('outra biblioteca', () => LibD(22).d);
  t('outra biblioteca formal', () => LibD.formal(23).d);
  t('sobrescrito base', () => Ov(30).d);
  final ov = Over(31);
  t('sobrescrito', () => '${ov.d} ${ov.log} ${ov.n} ${ov.superN}');
  final ovf = Over.formal(32);
  t('sobrescrito formal', () => '${ovf.d} ${ovf.log} ${ovf.n} ${ovf.superN}');
  t('sobrescrito segunda', () {
    ov.write(33);
    return '${ov.d} ${ov.log}';
  });
  t('subclasse de outra biblioteca', () => SubLib(25).d);
  t('subclasse de outra biblioteca formal', () => SubLib.formal(26).d);
  t('nao lido', () => Unread(27).seen);
  final ld = LibD(24);
  t('outra biblioteca segunda', () {
    ld.write(1);
    return ld.d;
  });
}
