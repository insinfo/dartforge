// The position of reads, writes, increments and instance creations in a stack trace.
class V {
  V operator +(Object o) => throw 'op';
  V operator -(Object o) => throw 'op';
  V operator *(Object o) => this;
}

class B {
  int get g => throw 'get';
  set g(int x) => throw 'set';
  int get s => 1;
  set s(int x) => throw 'set';
  V get v => V();
  set v(V x) => throw 'set';
  int? get n => null;
  set n(int? x) => throw 'set';
  int operator [](int i) => i == 0 ? throw 'iget' : 1;
  void operator []=(int i, int x) => throw 'iset';
  static set st(int x) => throw 'set';
  static int get st => 1;
  B get b => this;
  static int get sg => throw 'get';
  static set sg(int x) => throw 'set';
  static V get sv => V();
  static set sv(V x) => throw 'set';
  void own() {
    t('own set', () => s = 1);
    t('own set+=', () => s += 1);
    t('own set++', () => s++);
    t('own ++set', () => ++s);
    t('own get+=', () => g += 1);
    t('own get++', () => g++);
    t('own ++get', () => ++g);
    t('own op++', () => v++);
    t('own ++op', () => ++v);
    t('own op+=', () => v += 1);
    t('this set', () => this.s = 1);
    t('this ++', () => this.s++);
    t('this +=', () => this.s += 1);
    t('(this) +=', () => (this).s += 1);
    t('this..+=', () => this..s += 1);
    t('this[]', () => this[1] = 1);
    t('this[]++', () => this[1]++);
  }
}

class K {
  K() {
    throw 'K';
  }
  K.named([int? x]) {
    throw 'K';
  }
  factory K.fac() => throw 'K';
}

class KG<T> {
  KG() {
    throw 'K';
  }
  const KG.c(T x);
}

set top(int x) => throw 'set';
int get top => 1;
int get bad => throw 'get';

void t(String name, void Function() f) {
  try {
    f();
  } catch (e, s) {
    final frames = [
      for (final line in '$s'.split('\n'))
        if (RegExp(r'^#\d+ +(.*) \(.*main\.dart:(.*)\)$').firstMatch(line)
            case final m?)
          '${m[1]} ${m[2]}',
    ];
    print('$name: $e ${frames.take(2).join(' | ')}');
  }
}

class D extends B {
  void sup() {
    t('super set', () => super.s = 1);
    t('super set+=', () => super.s += 1);
    t('super set++', () => super.s++);
    t('super ++set', () => ++super.s);
    t('super get+=', () => super.g += 1);
    t('super op+=', () => super.v += 1);
    t('super op++', () => super.v++);
    t('super[]', () => super[1] = 1);
    t('super[]+=', () => super[1] += 1);
    t('super[]++', () => super[1]++);
    t('super get[]+=', () => super[0] += 1);
  }
}

extension E on int {
  int get eg => throw 'get';
  set eg(int x) => throw 'set';
  int get es => 1;
  set es(int x) => throw 'set';
  int operator [](int i) => i == 0 ? throw 'iget' : 1;
  void operator []=(int i, int x) => throw 'iset';
}

set topv(V x) => throw 'set';
V get topv => V();
set topb(int x) => throw 'set';
int get topb => throw 'get';

void main() {
  final b = B();
  dynamic d = b;
  B? q = b;
  final e = 1;
  b.own();
  D().sup();
  t('get', () => b.b.g);
  t('set', () => b.b.g = 1);
  t('set+=', () => b.b.s += 1);
  t('get+=', () => b.b.g += 1);
  t('op+=', () => b.b.v += 1);
  t('set*=', () => b.b.v *= 1);
  t('set??=', () => b.b.n ??= 1);
  t('++s', () => ++b.b.s);
  t('++g', () => ++b.b.g);
  t('++v', () => ++b.b.v);
  t('s++', () => b.b.s++);
  t('g++', () => b.b.g++);
  t('v++', () => b.b.v++);
  t('--v', () => --b.b.v);
  t('v--;', () {
    b.b.v--;
  });
  t('iset', () => b.b[1] = 2);
  t('iget', () => b.b[0]);
  t('iset+=', () => b.b[1] += 2);
  t('iget+=', () => b.b[0] += 2);
  t('++iset', () => ++b.b[1]);
  t('iset++', () => b.b[1]++);
  t('iget++', () => b.b[0]++);
  t('static', () => B.st = 1);
  t('static+=', () => B.st += 1);
  t('static++', () => B.st++);
  t('++static', () => ++B.st);
  t('top', () => top = 1);
  t('top+=', () => top += 1);
  t('top++', () => top++);
  t('++top', () => ++top);
  t('dset', () => d.b.g = 1);
  t('dset+=', () => d.b.s += 1);
  t('d++', () => d.b.s++);
  t('++d', () => ++d.b.s);
  t('q set', () => q?.s = 1);
  t('q set+=', () => q?.s += 1);
  t('q ++', () => q?.s++);
  t(
      'cascade set',
      () => b
        ..b
        ..s = 1);
  t(
      'cascade iset',
      () => b
        ..b
        ..[1] = 1);
  t(
      'cascade +=',
      () => b
        ..b
        ..s += 1);
  t('new', () => new K());
  t('K', () => K());
  t('new named', () => new K.named());
  t('K.named', () => K.named(2));
  t('new fac', () => new K.fac());
  t('fac', () => K.fac());
  t('KG', () => KG<int>());
  t('new KG', () => new KG<int>());
  t('new spaced', () => new /* a */ KG<int>());
  t('bad', () => bad + 1);
  t('neg', () => -(b.b.g));
  t('throw', () => 1 == 2 ? 1 : throw 'x');
  t('as', () => (d as Object) as int);
  t('is!', () => d.b.b!.g);
  t('interp', () => 'a ${b.b.g} b');
  t('if', () {
    if (b.b.g == 1) print(1);
  });
  t('ret', () {
    return print(b.b.g);
  });
  t('list', () => [1, b.b.g]);
  t('spread', () => [...b.b.g as dynamic]);
  t('rec', () => (1, b.b.g));
  t('eq', () => b.b.g == 3);
  t('and', () => 1 == 1 && b.b.g == 3);
  t('sget+=', () => B.sg += 1);
  t('sget++', () => B.sg++);
  t('++sget', () => ++B.sg);
  t('sop+=', () => B.sv += 1);
  t('sop++', () => B.sv++);
  t('++sop', () => ++B.sv);
  t('sset*=', () => B.sv *= 1);
  t('tget+=', () => topb += 1);
  t('tget++', () => topb++);
  t('++tget', () => ++topb);
  t('top+=', () => topv += 1);
  t('top++', () => topv++);
  t('++top', () => ++topv);
  t('tset*=', () => topv *= 1);
  t('ext set', () => e.es = 1);
  t('ext set+=', () => e.es += 1);
  t('ext set++', () => e.es++);
  t('ext ++set', () => ++e.es);
  t('ext get+=', () => e.eg += 1);
  t('ext get++', () => e.eg++);
  t('ext []=', () => e[1] = 1);
  t('ext []+=', () => e[1] += 1);
  t('ext []++', () => e[1]++);
  t('ext get[]+=', () => e[0] += 1);
  t('E set', () => E(e).es = 1);
  t('E set+=', () => E(e).es += 1);
  t('E []=', () => E(e)[1] = 1);
  t(
      'casc get+=',
      () => b
        ..b
        ..g += 1);
  t(
      'casc op+=',
      () => b
        ..b
        ..v += 1);
  t(
      'casc set*=',
      () => b
        ..b
        ..v *= 1);
  t('casc []+=', () => b..[1] += 1);
  t('casc get[]+=', () => b..[0] += 1);
  t('casc b.s', () => b..b.s = 1);
  t('casc b.s+=', () => b..b.s += 1);
  t('casc ??=', () => b..n ??= 1);
  t(
      'q casc',
      () => q
        ?..b
        ..s = 1);
  t(
      'q casc+=',
      () => q
        ?..b
        ..s += 1);
  t('q[]', () => q?[1] = 1);
  t('q[]+=', () => q?[1] += 1);
  t('q[]++', () => q?[1]++);
  t('q ++s', () => ++q!.s);
  t('q ??=', () => q?.n ??= 1);
  t('d[]', () => d[1] = 1);
  t('d[]+=', () => d[1] += 1);
  t('d[]++', () => d[1]++);
  t('d op+=', () => d.v += 1);
  t('d op++', () => d.v++);
  t('d get+=', () => d.g += 1);
  t('d get++', () => d.g++);
  t('local op+=', () {
    var v = V();
    v += 1;
  });
  t('local op++', () {
    var v = V();
    v++;
  });
  t('local ++op', () {
    var v = V();
    ++v;
  });
  t('local spaced', () {
    var v = V();
    v /* a */ ++;
  });
  t('spaced +=', () => b.s /* a */ += 1);
  t('spaced []', () => b /* a */ [1] = 1);
  t('bang', () => b.b!.s = 1);
  t('nsm', () => d.zz = 1);
  t('nsm+=', () => d.zz += 1);
  t('list[]', () => <int>[][3] = 1);
  t('list[]+=', () => <int>[][3] += 1);
  t('list[]++', () => <int>[][3]++);
  t('list get', () => <int>[][3]);
  t('list length', () => (const <int>[] as dynamic).length = 3);
  t('cast', () => b.s = d);
  t('cast arg', () => b[d]);
  t('cast local', () {
    int x = d;
  });
  t('cast ret', () {
    int f() => d;
    f();
  });
  t('cast call', () => K.named(d));
  t('cast op', () => 1 + (d as dynamic));
  t('cast list', () => <int>[d]);
  t('cast set', () => <int>{d});
  t('cast key', () => <int, int>{d: 1});
  t('cast value', () => <int, int>{1: d});
  t('cast if element', () => <int>[if (e == 1) d]);
  t('cast for element', () => <int>[for (var i = 0; i < 1; i++) d]);
  t('cast elements', () => <int>[1, 2, d]);
  t('cast if', () {
    if (d) print(1);
  });
  t('cast not', () => !d);
  t('cast and', () => d && true);
  final dynamic fd = b;
  final B? fq = [b, null][0];
  late final B lf = B();
  final (pf,) = (b,);
  var (pv,) = (b,);
  var v = B();
  t('final +=', () => b.s += 1);
  t('var +=', () => v.s += 1);
  t('(final) +=', () => ((b)).s += 1);
  t('final dynamic +=', () => fd.s += 1);
  t('final get+=', () => b.g += 1);
  t('final op+=', () => b.v += 1);
  t('final *=', () => b.v *= 1);
  t('final ++', () => b.s++);
  t('++ final', () => ++b.s);
  t('final ??=', () => b.n ??= 1);
  t('final =', () => b.s = 1);
  t('final []+=', () => b[1] += 1);
  t('final! +=', () => fq!.s += 1);
  t('late final +=', () => lf.s += 1);
  t('pattern final +=', () => pf.s += 1);
  t('pattern var +=', () => pv.s += 1);
  if (fq != null) t('promoted final +=', () => fq.s += 1);
  for (final z in [b]) t('for final +=', () => z.s += 1);
  for (var z in [b]) t('for var +=', () => z.s += 1);
  try {
    throw b;
  } on B catch (z) {
    t('catch +=', () => z.s += 1);
  }
  if (b case final B z) t('case final +=', () => z.s += 1);
  if (b case B z) t('case +=', () => z.s += 1);
  void parameter(B p) => t('parameter +=', () => p.s += 1);
  parameter(b);
  t('value of final +=', () => print(b.s += 1));
  t('final here +=', () {
    final x = B();
    x.s += 1;
  });
  t('-- final', () => --b.s);
  t('++ final get', () => ++b.g);
  t('++ final op', () => ++b.v);
  t('++ (final)', () => ++(b).s);
  t('++ var', () => ++v.s);
  t('++ final []', () => ++b[1]);
  t('++ late final', () => ++lf.s);
  t('++ final!', () => ++fq!.s);
  t('value of ++ final', () => print(++b.s));
}
