// Compound assignments whose getter is not in the class of the setter.
class S {
  int _v = 1;
  set v(int x) {
    print('set $x');
    _v = x;
  }

  String? _s;
  set s(String? x) => _s = x;
}

class G extends S {
  int get v {
    print('get');
    return _v;
  }

  String? get s => _s;
  void bump() {
    v += 2;
    this.v++;
    ++v;
    s ??= 'x';
    s = s! + 'y';
    print('$_v $_s');
  }
}

mixin GetM on S {
  int get v => _v * 10;
}

class GM extends S with GetM {}

abstract interface class IG {
  int get w;
}

abstract class SW {
  int store = 5;
  set w(int x) => store = x;
}

class Both extends SW implements IG {
  @override
  int get w => store + 100;
}

T bounded<T extends G>(T t) {
  t.v += 5;
  t.v ??= 3;
  t.s ??= 'b';
  return t;
}

class F {
  int x = 3;
  num n = 1;
}

class FG extends F {
  @override
  int get x => super.x + 100;
  void own() {
    x += 1;
    x++;
    x ??= 5;
  }
}

class FS extends F {
  @override
  set x(int v) {
    print('FS $v');
    super.x = v;
  }
}

class Priv {
  int _p = 2;
}

class PG extends Priv {
  int get _p => super._p + 1;
}

G? maybe(bool b) => b ? G() : null;

class St {
  static int _a = 1;
  static int get a => _a;
  static set a(int v) => _a = v * 2;
}

void main() {
  final own = FG()..own();
  print(own.x);
  final g = G();
  g.v += 4;
  print(g.v++);
  print(--g.v);
  g.bump();
  print(bounded(G()).s);
  final gm = GM();
  gm.v += 1;
  print(gm._v);
  gm.v -= 1;
  print(gm._v);
  final b = Both();
  b.w *= 2;
  print(b.store);
  b.w |= 1;
  print(b.store);
  F f = FG();
  f.x += 1;
  print(f.x);
  f.x++;
  print(f.x);
  f.n += 1.5;
  print(f.n);
  F h = FS();
  h.x += 1;
  h.x ??= 9;
  print(h.x);
  Priv p = PG();
  p._p += 1;
  print(p._p);
  maybe(true)?.v += 3;
  maybe(false)?.v += 3;
  print(maybe(true)?.s ??= 'q');
  St.a += 3;
  print(St.a);
  dynamic d = G();
  d.v += 1;
  print(d.v);
  g
    ..v += 1
    ..s ??= 'z';
  print(g.s);
}
