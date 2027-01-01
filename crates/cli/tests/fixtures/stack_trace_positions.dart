// The position of every form of call in a stack trace: the name of a function,
// or what follows the name of a value that the call reads.
int boom(int x) => throw x;
var gf = (int x) => boom(x);

class C {
  var f = (int x) => boom(x);
  static var sf = boom;
  int Function(int) get g => boom;
  int m(int x) => f(x);
  int m2(int x) => this.f(x);
  int m3(int x) => g(x);
  int call(int x) => boom(x);
  int m4() => this(1);
  int operator [](int i) => boom(i);
  int operator +(int i) => boom(i);
  int operator -() => boom(1);
}

class D extends C {
  int s() => super.f(1);
  int s2() => super + 1;
  int s3() => -super;
  int s4() => super[1];
}

X id<X>(X x) => boom(1) as X;
void show(String name, StackTrace trace) {
  final frames = [
    for (final line in '$trace'.split('\n'))
      if (RegExp(r'^#\d+ +(.*) \(file:.*/main\.dart:(.*)\)$').firstMatch(line)
          case final m?)
        '${m[1]} ${m[2]}',
  ];
  print('$name: ${frames.join(' | ')}');
}

void t(String name, void Function() f) {
  try {
    f();
  } catch (e, s) {
    show(name, s);
  }
}

int two(int x) {
  throw x;
}

int Function(int) mk() => boom;
int Function(int) Function() mk2() => mk;

class K {
  int Function(int) mk() => boom;
  static int Function(int) smk() => boom;
  static int sm(int x) => boom(x);
  int m(int x) => boom(x);
  X gm<X>(X x) => boom(1) as X;
  K get me => this;
  List<int Function(int)> l = [boom];
  K();
  K.named(int x) {
    boom(x);
  }
}

extension E on K {
  int em(int x) => boom(x);
  int Function(int) get eg => boom;
  int call(int x) => boom(x);
}

extension type T(int i) {
  int tm(int x) => boom(x);
  int call(int x) => boom(x);
  int Function(int) get tg => boom;
}
void first() {
  final c = C();
  final d = D();
  final l = [boom];
  int Function(int)? n = boom;
  int inner(int x) => boom(x);
  final gen = id;
  dynamic dy = boom;
  dynamic dc = c;
  t('global', () => gf(1));
  t('field', () => c.f(1));
  t('static', () => C.sf(1));
  t('getter', () => c.g(1));
  t('m', () => c.m(1));
  t('m2', () => c.m2(1));
  t('m3', () => c.m3(1));
  t('object', () => c(1));
  t('this', () => c.m4());
  t('list', () => l[0](1));
  t('paren', () => (boom)(1));
  t('closure', () => ((int x) => boom(x))(1));
  t('nullable', () => n!(1));
  t('nullaware', () => n?.call(1));
  t('call', () => n!.call(1));
  t('local', () => inner(1));
  t('generic', () => gen<int>(1));
  t('dynamic', () => dy(1));
  t('dynamic object', () => dc(1));
  t('dynamic member', () => dc.m(1));
  t('index', () => c[1]);
  t('plus', () => c + 1);
  t('minus', () => -c);
  t('super', () => d.s());
  t('super+', () => d.s2());
  t('-super', () => d.s3());
  t('super[]', () => d.s4());
  t(
      'cascade',
      () => c
        ..m(1)
        ..m2(2));
  t('result', () => (() => boom)()(1));
  t('new', () => C().m(1));
  t('spaces', () => gf(1));
}

void second() {
  final c = K();
  dynamic dc = c;
  final r = (boom, f: boom);
  final int Function(int)? n = c.l.isEmpty ? null : boom;
  X gl<X>(X x) => boom(1) as X;
  t('mk()()', () => mk()(1));
  t('mk2()()()', () => mk2()()(1));
  t('c.mk()()', () => c.mk()(1));
  t('K.smk()()', () => K.smk()(1));
  t('K.sm()', () => K.sm(1));
  t('id<int>', () => id<int>(1));
  t('gl<int>', () => gl<int>(1));
  t('c.gm<int>', () => c.gm<int>(1));
  t('c.me.m', () => c.me.m(1));
  t('c.me.l[0]', () => c.me.l[0](1));
  t('c?.m', () => c.me.l.first(1));
  t('named', () => K.named(1));
  t('new named', () => new K.named(1));
  t('em', () => c.em(1));
  t('E(c).em', () => E(c).em(1));
  t('eg', () => c.eg(1));
  t('ext call', () => c(1));
  t('T.tm', () => T(1).tm(1));
  t('T.tg', () => T(1).tg(1));
  t('T()', () => T(1)(1));
  t('record', () => r.$1(1));
  t('record f', () => r.f(1));
  t('dyn', () => dc.l[0](1));
  t('dyn2', () => dc.me.mk()(1));
  t('mk()!', () => (mk() as int Function(int)?)!(1));
  t('n! spaces', () => n!(1));
  t('.call', () => boom.call(1));
  t('as', () => (c as dynamic).m(1));
  t('throw', () => throw 1);
  t('cascade', () => c..l[0](1));
  t('cascade2', () => c..mk()(1));
  t('nul', () => (c as K?)?.mk()(1));
  t('list2', () => [boom][0](1));
  t('string', () => 'a'.codeUnitAt(9));
  t('two', () => two(two(1)));
  t('pre', () => ++c.l.length + boom(1));
  t('cond', () => (c.l.isEmpty ? two : boom)(1));
  t('assign', () {
    var x = boom;
    x(1);
  });
  t('this', () {
    c.me.l[0].call(1);
  });
  for (final f in [boom]) t('for', () => f(1));
  void loc() => boom(1);
  t('loc', loc);
  t('loc()', () => loc());
}

// The frame of a caller stays, also where its last call is to a local function
// that is called directly.
void third() {
  int in$ner(int x$y) {
    int async(int z) => boom(z);
    final f = (int a) => async(a);
    return f(x$y);
  }

  t('nested', () => in$ner(1));
}

void main() {
  int last(int x) {
    try {
      throw x;
    } catch (e, s) {
      show('last', s);
      return 0;
    }
  }

  first();
  second();
  third();
  last(1);
}
