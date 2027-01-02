// The name of every kind of function in a stack trace, also of a local one that looks like
// a part that the compiler adds to a symbol.
Never boom() => throw 1;

class C {
  C();
  C.named();
  C.throws() {
    boom();
  }
  C.initializer() : x = boom();
  factory C.made() => boom();
  int x = 1;
  late final int lazy = boom();
  late int lazyVariable = boom();
  static late final int lazyStatic = boom();
  static final int static_ = boom();
  int get g => boom();
  set s(int v) => boom();
  int operator +(int o) => boom();
  int operator [](int i) => boom();
  void operator []=(int i, int v) => boom();
  int operator -() => boom();
  bool operator ==(Object o) => boom();
  void m$dollar() => boom();
}

class new_ {
  new_() {
    boom();
  }
  new_.plain();
  void newer() => boom();
}

extension Named on int {
  int get g => boom();
  void m() => boom();
  static void st() => boom();
  void closure() => (() => boom())();
}

extension on String {
  void unnamed() => boom();
  void local() {
    void inner() => boom();
    inner();
  }
}

extension on bool {
  void second() => boom();
}

extension Later on double {
  void m() => boom();
}

extension type X(int i) {
  X.named(this.i) {
    boom();
  }
  X.throws() : i = boom();
  factory X.made() => boom();
  X.closure(this.i) {
    (() => boom())();
  }
  void m() => boom();
  int get g => boom();
  static void st() => boom();
}

extension type Y._(int i) {
  Y() : i = boom();
}

mixin M {
  void mm() => boom();
  late final int inMixin = boom();
}

class WithM with M {}

class Base {
  void copied() {}
  void local() {}
}

// A copy for each application, because of `super`.
mixin Copied on Base {
  void copied() {
    if (this is Base) boom();
    super.copied();
  }

  void local() {
    void app1() => boom();
    app1();
    super.local();
  }
}

class Once extends Base with Copied {}

class Twice extends Once with Copied {}

enum E {
  a;

  void m() => boom();
}

late final int lazyTop = boom();
final int top = boom();
void top$dollar() => boom();
var closureOfTop = () => boom();

void t(String name, void Function() f) {
  try {
    f();
  } catch (e, s) {
    final frames = [
      for (final line in '$s'.split('\n'))
        if (RegExp(r'^#\d+ +(.*) \(file:').firstMatch(line) case final m?) m[1]
    ];
    print('$name: ${frames[1]}');
  }
}

void main() {
  t('constructor', () => C.throws());
  t('initializer', () => C.initializer());
  t('factory', () => C.made());
  t('late field', () => C().lazy);
  t('late variable', () => C().lazyVariable);
  t('late static', () => C.lazyStatic);
  t('static', () => C.static_);
  t('getter', () => C().g);
  t('setter', () => C().s = 1);
  t('+', () => C() + 1);
  t('[]', () => C()[1]);
  t('[]=', () => C()[1] = 2);
  t('unary -', () => -C());
  t('==', () => C() == C());
  t('dollar', () => C().m$dollar());
  t('new_', () => new_());
  t('newer', () => new_.plain().newer());
  t('extension getter', () => 1.g);
  t('extension method', () => 1.m());
  t('extension static', () => Named.st());
  t('extension closure', () => 1.closure());
  t('unnamed extension', () => ''.unnamed());
  t('local of an unnamed extension', () => ''.local());
  t('second unnamed extension', () => true.second());
  t('extension after them', () => 1.5.m());
  t('extension type constructor', () => X.named(1));
  t('extension type initializer', () => X.throws());
  t('extension type factory', () => X.made());
  t('closure of an extension type constructor', () => X.closure(1));
  t('extension type method', () => X(1).m());
  t('extension type getter', () => X(1).g);
  t('extension type static', () => X.st());
  t('unnamed constructor of an extension type', () => Y());
  t('mixin', () => WithM().mm());
  t('late of a mixin', () => WithM().inMixin);
  t('copy of a mixin member', () => Once().copied());
  t('second copy of a mixin member', () => Twice().copied());
  t('local of a copy', () => Once().local());
  t('local of a second copy', () => Twice().local());
  t('enum', () => E.a.m());
  t('late top-level', () => lazyTop);
  t('top-level', () => top);
  t('top-level dollar', () => top$dollar());
  t('closure of a top-level variable', () => closureOfTop());
  t('local functions', () {
    void a$b() => boom();
    void async() => boom();
    void clo1() => boom();
    void $() => boom();
    void e1234abcd() => boom();
    void _x24_() => boom();
    void ent() => boom();
    for (final f in [a$b, async, clo1, $, e1234abcd, _x24_, ent]) {
      t('local', f);
    }
    a$b();
  });
  t('closure of a local', () {
    void new_() {
      (() => boom())();
    }

    new_();
  });
}
