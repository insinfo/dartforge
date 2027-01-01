// forms where a plain variable is read after a later operand changes it
class V {
  final int v;
  const V(this.v);
  V operator +(Object? o) => V(v + (o is V ? o.v : o as int));
  V operator -(Object? o) => V(v - (o is V ? o.v : o as int));
  V operator <<(Object? o) => V(v * 10 + (o is V ? o.v : o as int));
  V operator >>(Object? o) => V(v * 100 + (o is V ? o.v : o as int));
  bool operator <(Object? o) => v < (o as V).v;
  @override
  bool operator ==(Object o) => o is V && o.v == v;
  @override
  int get hashCode => v;
  int call(int a, [int b = 0, int c = 0]) => v * 100 + a * 10 + b;
  int m(int a, {int b = 0, int c = 0}) => v * 1000 + a * 100 + b * 10 + c;
  int get g => v;
  @override
  String toString() => 'V$v';
}

class Box {
  Box(this.name);
  String name;
  int f = 1;
  V w = V(1);
  List<int> list = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
  List<String> log = [];
  int operator [](int i) => list[i];
  void operator []=(int i, int v) {
    list[i] = v;
    log.add('$name[$i]=$v');
  }

  void add(Object? a, [Object? b]) => log.add('$name.add $a $b');
  Function get fn => (a, [b]) => '$name fn $a $b';
  String Function(Object?, [Object?]) get typed => (a, [b]) => '$name typed $a $b';
  V get callable => V(3);
  @override
  String toString() => '$name$log$f$w';
}

extension E on Box {
  String ext(Object? a, [Object? b]) => '$name ext $a $b';
  int get half => f;
  set half(int x) => f = x;
}

int sub(int a, int b) => b - a;
int second(int a, int b) => b * 10 + a;
int twice(int a, int b) => b + a + a;
String rec((int, int) r) => '$r';
T id<T>(T x) => x;
int seen = 0;

void main() {
  var x = 1;
  var b = Box('b');
  final e = Box('e');
  var v = V(1);
  int set(int n) => x = n;
  void t(String n, Object? Function() f) {
    Object? r;
    x = 1;
    b = Box('b');
    v = V(1);
    try {
      r = f();
    } catch (err) {
      r = 'threw ${err.runtimeType}';
    }
    print('$n: $r | $x $b ${e.log} $v');
    e.log.clear();
    e.f = 1;
  }

  // Calls: receiver, positional and named.
  t('static', () => sub(x, x = 5));
  t('static2', () => second(x, set(5)));
  t('static3', () => twice(x, x = 5));
  t('method', () => v.m(x, b: x = 2, c: x));
  t('method named', () => v.m(b: x, c: x = 3, x = 7));
  t('method named2', () => v.m(b: x, set(4)));
  t('receiver', () => v.m((v = V(5)).v, b: v.v));
  t('callable', () => v(x, x = 4));
  t('callable recv', () => v((v = V(9)).v));
  t('getter', () => b.typed(x, x = 4));
  t('getter recv', () => b.typed((b = e).f));
  t('getter fn', () => b.fn(x, x = 4));
  t('getter fn recv', () => b.fn((b = e).f));
  t('getter callable', () => b.callable(x, x = 4));
  t('ext', () => b.ext(x, x = 4));
  t('ext recv', () => b.ext((b = e).f));
  dynamic d = b;
  t('dyn', () {
    d = b;
    return d.typed(x, x = 4);
  });
  t('dyn recv', () {
    d = b;
    return d.typed((d = e).f);
  });
  t('dyn named', () {
    d = v;
    return d.m(b: x, c: x = 3, x = 7);
  });
  t('generic', () => id<Object?>((x, x = 3, x)));

  // Operators.
  t('plus', () => x + (x = 5) * x);
  t('user plus', () => v + (v = V(7)));
  t('user minus', () => v - (v = V(7)));
  t('shl', () => x << (x = 3));
  t('shr', () {
    x = 1024;
    return x >> (x = 3);
  });
  t('ushr', () {
    x = 1024;
    return x >>> (x = 3);
  });
  t('mod', () {
    x = -7;
    return x % (x = 4);
  });
  t('mod2', () {
    x = 7;
    return x % (x = -4);
  });
  t('div', () {
    x = 17;
    return x ~/ (x = 4);
  });
  t('mul', () => x * (x = 4));
  t('and', () {
    x = 6;
    return x & (x = 3);
  });
  t('or', () => x | (x = 4));
  t('xor', () => x ^ (x = 5));
  t('less', () => x < (x = 5));
  t('less user', () => v < (v = V(7)));
  t('equal', () => x == (x = 5));
  t('equal user', () => v == (v = V(7)));
  int? n = 1;
  t('equal null', () {
    n = null;
    return n == (n = 4);
  });
  t('equal null2', () {
    n = 4;
    return n != (n = null);
  });
  String? s = 'a';
  t('equal str', () {
    s = null;
    return s == (s = 'q');
  });
  t('identical', () => identical(v, v = V(1)));
  t('ifnull', () {
    n = null;
    return n ?? (n = 4);
  });
  t('concat', () {
    s = 'a';
    return s! + (s = 'b')! + s!;
  });
  t('interp', () => '$x ${x = 7} $x ${set(8)} $x');

  // Index.
  t('index', () => b.list[(x = 3)] + x);
  t('index recv', () => b.list[(b = e).f]);
  t('index store', () {
    b.list[x] = x = 2;
    return b.list;
  });
  t('index store recv', () {
    final l = b.list;
    b.list[x] = (b = e).f + 40;
    return l;
  });
  var l = <int>[];
  t('local list store', () {
    l = [1, 2, 3, 4];
    final k = l;
    l[x] = (l = [9, 9, 9]).length * 10;
    return '$k $l';
  });
  t('local list compound', () {
    l = [1, 2, 3, 4];
    final k = l;
    l[x] += (l = [9, 9, 9]).length * 10;
    return '$k $l';
  });
  t('local list compound2', () {
    l = [1, 2, 3, 4];
    l[x] += x = 3;
    return l;
  });
  t('list ifnull', () {
    final q = <int?>[null, null, null, null];
    q[x] ??= x = 3;
    return q;
  });
  t('incr', () {
    l = [1, 2, 3, 4];
    return '${l[x]++ + (x = 2)} $l';
  });
  t('user store', () {
    b[x] = x = 2;
    return b;
  });
  t('user store recv', () {
    final k = b;
    b[x] = (b = e).f;
    return k;
  });
  t('user compound', () {
    b[x] += x = 2;
    return b;
  });
  t('user compound recv', () {
    final k = b;
    b[x] += (b = e).f;
    return k;
  });
  t('map store', () {
    final m = <int, int>{};
    m[x] = x = 2;
    m[x] = (x = 8) + x;
    return m;
  });
  dynamic dl;
  t('dynamic store', () {
    dl = [1, 2, 3, 4];
    dl[x] = x = 2;
    return dl;
  });
  t('dynamic compound', () {
    dl = [1, 2, 3, 4];
    dl[x] += x = 2;
    return dl;
  });
  t('dynamic store recv', () {
    dl = [1, 2, 3, 4];
    final k = dl;
    dl[x] = (dl = [7]).length + 10;
    return k;
  });

  // Fields.
  t('field store', () {
    final k = b;
    b.f = (b = e).f + 10;
    return k;
  });
  t('field compound', () {
    final k = b;
    b.f += (b = e).f + 10;
    return k;
  });
  t('field compound user', () {
    final k = b;
    b.w += (b = e).f + 10;
    return k;
  });
  t('ext store', () {
    final k = b;
    b.half = (b = e).f + 10;
    return k;
  });
  t('ext compound', () {
    final k = b;
    b.half += (b = e).f + 10;
    return k;
  });
  t('dynamic field', () {
    d = b;
    d.f = (d = e).f + 10;
    return b;
  });
  t('dynamic field compound', () {
    d = b;
    d.f += (d = e).f + 10;
    return b;
  });
  t('local compound', () => x += (x = 5));
  t('local compound user', () => v += (v = V(5)).v);
  t('local ifnull', () {
    n = null;
    return n ??= (n = 6)! + 1;
  });

  // Cascades.
  t('cascade', () {
    final k = b;
    final r = b
      ..add(x, x = 2)
      ..add((b = e).f)
      ..add(x)
      ..f = 7
      ..[x] = x = 3;
    return '$k ${identical(r, k)}';
  });
  t('cascade null', () {
    Box? q = b;
    final r = q
      ?..add(x, x = 2)
      ..add((q = e).f)
      ..add(x);
    return '$b ${identical(r, b)}';
  });
  t('cascade fn', () {
    final k = b;
    b
      ..typed((b = e).f)
      ..log.add('p')
      ..f += x = 5;
    return k;
  });
  t('cascade dyn', () {
    d = b;
    d
      ..add((d = e).f)
      ..add('p')
      ..[x] = x = 2;
    return b;
  });
  t('null aware', () {
    Box? q = b;
    return q?.typed((q = null) == null, q);
  });
  t('null aware store', () {
    Box? q = b;
    q?.f = (q = e).f + 30;
    return b;
  });
  t('null aware index', () {
    Box? q = b;
    q?[x] = (q = e).f + x + (x = 30);
    return b;
  });

  // Collections and records.
  t('list', () => [x, x = 2, ...[x, x = 3], x, if (x == 3) x = 4, for (var i = 0; i < 2; i++) x++, x]);
  t('map', () => {x: x = 2, 'k': x, ...{'m': x = 5}, 'z': x});
  t('set', () => {x, x = 2, ...{x = 3}, x});
  t('record', () => (x, a: x, b: x = 2, x, c: x = 3, x));
  t('const like', () => rec((x, x = 9)));

  // Patterns.
  t('switch', () {
    return switch (x) {
      int a when (x = 3) == 9 => 'no $a',
      3 => 'three',
      1 => 'one $x',
      _ => 'other $x',
    };
  });
  t('switch stmt', () {
    switch (x) {
      case int a when set(3) == 9:
        return 'no $a';
      case 3:
        return 'three';
      case 1:
        return 'one $x';
      default:
        return 'other';
    }
  });
  t('if case', () {
    if (x case > 0 && int q when (x = 9) > 1 && q == 1) return 'q $q $x';
    return 'none';
  });
  t('assign pattern', () {
    var y = 2;
    (x, y) = (y, x);
    return '$x $y';
  });
  t('assign pattern list', () {
    l = [x, 5];
    (x, l) = (l[1], [x]);
    return '$x $l';
  });
  t('getter pattern', () {
    final Box(f: p, w: V(v: q)) = b;
    return '$p $q';
  });
  // Conditions and tests.
  t('is', () {
    Object o = b;
    return o is Box && (o = e) is Box && identical(o, e);
  });
  t('cond', () => x == 1 ? (x = 2) + x : x);
  t('assert args', () {
    final a = [0, 0, 0, 0];
    a.setRange(x, x = 3, [x, x + 1]);
    return a;
  });
  t('string', () {
    s = 'abcabc';
    return s!.indexOf('b', x = 2) + s!.length * x;
  });
  t('string recv', () {
    s = 'abcabc';
    return s!.substring(x, (s = 'zz')!.length + x);
  });
  t('list methods', () {
    l = [5, 6, 7];
    final k = l;
    l.insert(x, (l = [1]).length);
    return '$k $l';
  });
  t('list add', () {
    l = [5, 6, 7];
    final k = l;
    l.add((l = [1]).length);
    return '$k $l';
  });
  t('clamp', () => x.clamp(x = 3, x = 4));
  t('compareTo', () => x.compareTo(x = 3));
  t('remainder', () {
    x = 9;
    return x.remainder(x = 4);
  });
}
