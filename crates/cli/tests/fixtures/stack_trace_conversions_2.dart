// The position of the conversion of a `dynamic` value: members, chains, patterns and suspended bodies.
class M {
  const M();
  dynamic operator +(Object x) => this;
  dynamic get foo => this;
}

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

dynamic d0 = const M();
int early = d0;

class S {
  static int a = d0;
  static final int b = d0;
}

class F1 {
  int i = d0;
}

class F2 {
  int i;
  F2() : i = d0;
}

class F3 {
  int i;
  F3(this.i);
}

class F4 extends F3 {
  F4() : super(d0);
}

class F5 {
  late int i = d0;
}

class F6 {
  F6(int x);
  F6.r() : this(d0);
  factory F6.f() = F6.r;
}

class F7 {
  int i;
  F7(dynamic q)
      : i = q.foo,
        assert(q != null);
}

class C {
  dynamic f;
  int i = 0;
  C? get me => this;
  C? get nul => null;
  static int si = 0;
  static int? sn;
  int? n;
  dynamic get g => d0;
  int get gi => d0;
  int ex() => d0;
  Future<int> as() async => d0;
  Future<int> as2() async {
    return d0;
  }

  Future<int> as3() async {
    int x = await d0;
    return x;
  }

  Iterable<int> sy() sync* {
    yield d0;
  }

  Iterable<int> sy2() sync* {
    yield* d0;
  }

  Stream<int> ast() async* {
    yield d0;
  }
}

int ti(int x) => x;
int tio([int x = 0]) => x;
int top = 0;
int? topn;
Future<void> ta(String name, dynamic Function() f) async {
  try {
    final v = f();
    if (v is Stream)
      await v.toList();
    else
      await v;
  } catch (e, s) {
    try {
      t(name, () => Error.throwWithStackTrace(e, s));
    } catch (_) {}
  }
}

extension on int {
  int get dd => d0;
}

extension Named on String {
  int get dd => d0;
}

extension on double {
  int get dd => d0;
}

class Slots {
  dynamic operator [](int i) => d0;
  void operator []=(int i, int v) {}
}

extension type X(int i) {
  X.n() : i = d0;
  int m() => d0;
}
void main() async {
  final o = C();
  dynamic d = d0;
  dynamic x;
  t('top init', () => early);
  t('static init', () => S.a);
  t('static final', () => S.b);
  t('F1', () => F1());
  t('F2', () => F2());
  t('F3', () => F3(d));
  t('F4', () => F4());
  t('F5', () => F5().i);
  t('F6', () => F6.r());
  t('F6f', () => F6.f());
  t('F7', () => F7(d));
  t('getter', () => o.gi);
  t('method', () => o.ex());
  t('chain me?.', () => ti(o.me?.g));
  t('chain nul?.', () => ti(o.nul?.g));
  t('chain long', () => ti(o.me?.me?.g));
  t('chain long2', () => ti(o.me?.me!.g.foo));
  t('x += d', () {
    x = d;
    ti(x += 1);
  });
  t('o.f += d', () {
    o.f = d;
    ti(o.f += 1);
  });
  t('o.f ??= d', () {
    o.f = null;
    ti(o.f ??= d);
  });
  t('o.f++', () {
    o.f = d;
    ti(o.f++);
  });
  t('++o.f', () {
    o.f = d;
    ti(++o.f);
  });
  t('n ??= d', () {
    int? n;
    n ??= d;
  });
  t('o.n ??= d', () {
    o.n ??= d;
  });
  t('sn ??= d', () {
    C.sn ??= d;
  });
  t('topn ??= d', () {
    topn ??= d;
  });
  t('nested arg', () => ti(ti(d)));
  t('opt', () => tio(d));
  t('sy', () => o.sy().toList());
  t('sy2', () => o.sy2().toList());
  t('unnamed ext', () => 1.dd);
  t('named ext', () => ''.dd);
  t('unnamed ext 2', () => 1.5.dd);
  final slots = Slots();
  t('[] =', () => slots[0] = d);
  t('[] = (d)', () => slots[0] = (d));
  t('[] +=', () => slots[0] += 1);
  t('[] ??=', () => slots[0] ??= d);
  t('[]++', () => slots[0]++);
  t('++[]', () => ++slots[0]);
  t('value of [] +=', () => ti(slots[0] += 1));
  t('[...d]', () => [...d]);
  t('[...?d]', () => [...?d]);
  t('{...d}', () => <int>{...d});
  t('{...d} map', () => <int, int>{...d});
  t('[for in d]', () => [for (final v in d) v]);
  t('[for int in]', () => [for (final int v in [d]) v]);
  t('named record', () {
    ({int a, int b}) v = (a: 1, b: d);
  });
  t('nested closure', () {
    final f = C();
    f.f = d;
    void inner() {
      () {
        f.f += 1;
        ti(f.f += 1);
      }();
    }

    inner();
  });
  t('X.m', () => X(1).m());
  t('X new', () => X(d));
  t('assert', () {
    assert(1 == 1);
    int a = 1, b = d;
  });
  t('two lines', () {
    int a = d;
  });
  t('record destruct', () {
    final (int a, int b) = (1, d) as (int, dynamic);
  });
  t('decl destruct', () {
    var (int a, b) = (d, 1);
  });
  t('assign destruct', () {
    int a, b;
    (a, b) = (1, d);
  });
  t('list pattern', () {
    final [int a] = [d];
  });
  t('for in', () {
    for (int v in [d]) {}
  });
  t('for in ex', () {
    int v;
    for (v in [d]) {}
  });
  t('ret in try', () {
    int h() {
      try {
        return d;
      } finally {
        x = 1;
      }
    }

    h();
  });
  t('switch', () {
    int v = switch (1) { 1 => d, _ => 2 };
  });
  t('throw', () {
    dynamic nn;
    throw nn;
  });
  t('fn conv', () {
    void Function() f = d;
  });
  t('arg fn', () {
    [1].map<int>((e) => d).toList();
  });
  t('as int', () {
    d as int;
  });
  t('late 2', () {
    late int q;
    q = d;
  });
  t('strint', () {
    String s = '${d}';
    List<int> l = d;
  });
  t('gen', () {
    T h<T>(dynamic x) => x;
    h<int>(d);
  });
  t('gen2', () {
    T h<T>(T x) => x;
    dynamic hh = h<int>;
    hh(d);
  });
  t('dyn call', () {
    dynamic f = (int x) => x;
    f(d);
  });
  t('dyn meth', () {
    dynamic f = o;
    f.i = d;
  });
  await ta('as', () => o.as());
  await ta('as2', () => o.as2());
  await ta('as3', () => o.as3());
  await ta('ast', () => o.ast());
  MoreSlots().all();
  Slots? q = slots;
  t('q?[] +=', () => q?[0] += 1);
  t('q?[]++', () => q?[0]++);
  t('++q?[]', () => ++q?[0]);
  t('(q)[] +=', () => (slots)[0 /* ] */] /* + */ += 1);
  t('ext [] =', () => true[0] = d);
  t('ext [] +=', () => true[0] += 1);
  t('ext [] ??=', () => true[0] ??= d0);
  t('ext []++', () => true[0]++);
  t('++ext []', () => ++true[0]);
  t('Ext() [] +=', () => Indexed(true)[0] += 1);
  t('unnamed ext 3', () => true.dd);
}

class MoreSlots extends Slots {
  void all() {
    t('this[] =', () => this[0] = d0);
    t('this[] +=', () => this[0] += 1);
    t('this[] ??=', () => this[0] ??= d0);
    t('this[]++', () => this[0]++);
    t('++this[]', () => ++this[0]);
    t('super[] =', () => super[0] = d0);
    t('super[] +=', () => super[0] += 1);
    t('super[]++', () => super[0]++);
    t('++super[]', () => ++super[0]);
  }
}

extension Indexed on bool {
  dynamic operator [](int i) => d0;
  void operator []=(int i, int v) {}
}

extension on bool {
  int get dd => d0;
}
