// `value(…)` runs the `call` of an extension or of an extension type. When the
// value is an instance member of a class, the order is the receiver, the
// arguments, the member and the call, as when its value is a function. Any other
// value is there before the arguments: in parentheses, `a.g.call(…)`, `Ext(a.g)(…)`,
// static, top-level, of `super`, of an extension, of a record, a variable.
class Token {
  final String from;
  Token(this.from);
}

extension Invoke on Token {
  String call(int n, {int? named}) => '$from/$n/$named';
  String get extended => from;
}

extension Generic<T> on List<T> {
  String call<S>(T first, [S? second]) => '$T $S $first $second';
}

extension type Box(Token t) {
  String call(int n) => 'box ${t.from}/$n';
}

final log = <String>[];

Token token(String from) {
  log.add('get $from');
  return Token(from);
}

int arg([int n = 1]) {
  log.add('arg $n');
  return n;
}

Never fail() {
  log.add('fail');
  throw 'failed';
}

Token get top => token('top');
Token topField = Token('field');

abstract class Api {
  Token get api;
}

mixin M {
  Token get mixed => token('mixed');
  String inMixin() => mixed(arg());
}

class Above {
  Token get above => token('above');
  Token both = Token('superfield');
}

class A extends Above with M implements Api {
  A(this.name);
  final String name;
  Token get g => token('$name.g');
  @override
  Token get api => token('$name.api');
  Box get box => Box(token('$name.box'));
  List<num> get list {
    log.add('get list');
    return [1];
  }

  Token field = Token('first');
  late Token lazy = token('lazy');
  Token? nullable = Token('nullable');
  Box boxField = Box(Token('first box'));
  static Token get still => token('still');
  static Token stillField = Token('still field');
  String implicit() => g(arg());
  String implicitField() => field(change());
  String implicitThis() => this.g(arg());
  String implicitBox() => box(arg());
  String implicitStatic() => still(arg());
  String onSuper() => super.above(arg());
  String onSuperField() => super.both(arg());
  int change() {
    log.add('change');
    field = Token('second');
    boxField = Box(Token('second box'));
    return 2;
  }

  String closure() => (() => g(arg()))();
  String twice() => g(arg(), named: arg(2));
}

extension OnA on A {
  Token get extensionGetter => token('extension getter');
  String fromExtension() => g(arg());
  String fromExtensionOwn() => extensionGetter(arg());
  String fromExtensionField() => field(change());
}

extension type View(A a) implements A {
  Token get own => token('view');
  String inside() => own(arg());
  String shown() => g(arg());
}

class G<T extends A> {
  final T a;
  G(this.a);
  String bound() => a.g(arg());
}

extension Conv on double {
  String call(int n, [Function? f]) => '$this/$n/${f?.call()}';
}

extension Get on int {
  String Function(int) get call {
    log.add('get call');
    return (a) => 'call of $this: $a';
  }
}

extension type Num(int i) {
  String Function(int) get call {
    log.add('get call');
    return (a) => 'num $i.$a';
  }
}

class B {
  B(this.name);
  final String name;
  Token get g => token('$name.g');
  Box get box => Box(token('$name.box'));
  double get d {
    log.add('get d');
    return 1.5;
  }

  int get i {
    log.add('get i');
    return 5;
  }

  Num get number {
    log.add('get number');
    return Num(6);
  }

  late int unset;
  B? other;
  int count = 0;
  int get next => ++count;
  Token get bump {
    count += 10;
    return Token('bump $count');
  }

  Token get fails => throw 'getter failed';
  String counted() => bump(count);
  String countedNext() => bump(next, named: count);
  String implicitGetter() => i(arg());
}

Future<int> later(int n) async {
  log.add('later $n');
  await null;
  log.add('came $n');
  return n;
}

Future<String> waits(B b) async => b.g(await later(1));
Future<String> waitsTwice(B b) async => b.g(await later(1), named: await later(2));
Future<String> waitsReceiver(Future<B> b) async => (await b).g(await later(1));
Future<String> waitsBox(B b) async {
  final r = b.box(await later(3));
  return r;
}

Stream<String> yields(B b) async* {
  for (var i = 0; i < 2; i++) {
    yield b.g(await later(i), named: i);
  }
}

Iterable<String> lazily(B b) sync* {
  for (var i = 0; i < 2; i++) {
    yield b.g(arg(i), named: i);
  }
}

void main() async {
  void show(String label, Object? Function() f) {
    log.clear();
    Object? r;
    try {
      r = f();
    } catch (e) {
      r = 'threw ${e is String ? e : 'an error'}';
    }
    print('$label: ${log.join(', ')} => $r');
  }

  final a = A('a'), b = A('b');
  A next() {
    log.add('receiver');
    return a;
  }

  show('getter', () => a.g(arg()));
  show('receiver first', () => next().g(arg()));
  show('two arguments', () => a.g(arg(), named: arg(2)));
  show('constant argument', () => next().g(7));
  show('argument throws', () => a.g(fail()));
  show('second throws', () => a.g(arg(), named: fail()));
  show('interface', () => (a as Api).api(arg()));
  show('mixin', () => a.mixed(arg()));
  show('superclass', () => a.above(arg()));
  show('parentheses', () => (a.g)(arg()));
  show('call written', () => a.g.call(arg()));
  show('extension getter', () => a.extensionGetter(arg()));
  show('top-level', () => top(arg()));
  show('static', () => A.still(arg()));
  show('explicit', () => Invoke(a.g)(arg()));
  show('explicit call', () => Invoke(a.g).call(arg()));
  show('field changed', () => a.field(a.change()));
  a.field = Token('first');
  show('field changed, named', () => a.field(arg(), named: a.change()));
  show('lazy', () => a.lazy(arg()));
  show('top-level field', () => topField((topField = Token('other')).from.length));
  show('static field', () => A.stillField((A.stillField = Token('other')).from.length));
  show('box', () => a.box(arg()));
  a.boxField = Box(Token('first box'));
  show('box field', () => a.boxField(a.change()));
  show('box parentheses', () => (a.box)(arg()));
  A v = a;
  show('receiver changed', () => v.g((v = b).name.length));
  v = a;
  show('receiver changed, box', () => v.box((v = b).name.length));
  A? n = a;
  show('null aware', () => n?.g(arg()));
  n = null;
  show('null aware, null', () => n?.g(arg()));
  show('cascade', () => (next()..g(arg())..box(arg(3))).name);
  show('generic', () => a.list<String>(arg(), 'x'));
  show('generic inferred', () => a.list(arg(), 2.5));
  show('implicit', a.implicit);
  a.field = Token('first');
  show('implicit field', a.implicitField);
  show('implicit this', a.implicitThis);
  show('implicit box', a.implicitBox);
  show('implicit static', a.implicitStatic);
  show('super', a.onSuper);
  show('super field', a.onSuperField);
  show('in a closure', a.closure);
  show('in a mixin', a.inMixin);
  show('twice', a.twice);
  show('in an extension', a.fromExtension);
  show('in an extension, its own', a.fromExtensionOwn);
  a.field = Token('first');
  show('in an extension, field', a.fromExtensionField);
  show('extension type', () => View(a).own(arg()));
  show('extension type, inside', View(a).inside);
  show('extension type, shown', () => View(a).g(arg()));
  show('extension type, shown inside', View(a).shown);
  show('bound', G(a).bound);
  final r = (t: token('record'), u: 1);
  show('record', () => r.t(arg()));
  show('inner call', () => a.g(a.g(arg()).length));
  show('index', () => [a][arg(0)].g(arg()));
  final t = a.nullable;
  if (t != null) show('local', () => t(arg()));
  show('bang', () => a.nullable!(arg()));
  for (var i = 0; i < 2; i++) {
    show('loop $i', () => a.g(i++ == 0 ? arg(i) : arg(9)));
  }

  final c = B('c');
  B? none = c.other;
  show('field as argument', c.counted);
  show('fields as arguments', c.countedNext);
  show('field of the receiver', () => c.bump(c.count));
  show('late argument', () => c.g(c.unset));
  show('getter throws', () => c.fails(arg()));
  show('getter throws, constant', () => c.fails(3));
  show('function argument', () => c.d(arg(), () => c.g(arg(5))));
  late B unset;
  void set() => unset = c;
  show('late receiver', () => unset.g(arg()));
  set();
  show('late receiver, set', () => unset.g(arg()));
  var x = 1;
  show('variable', () => c.g(x, named: x++));
  show('variable, last', () => c.g(x++, named: x));
  show('variable, pattern', () => c.g(x, named: ((x, _) = (9, 0)).$1));
  show('list', () => [c.g(arg()), c.box(arg(2))].join('|'));
  show('condition', () => c.g(arg()).isEmpty ? 0 : c.box(arg(2)));
  show('inner calls', () => c.g(c.box(arg()).length, named: c.g(arg(2)).length));
  show('calls in a chain', () => c.g(arg()).length(arg(2)).length(arg(3)));
  show('no receiver', () => none?.g(arg()).length.isEven);
  show('no receiver, twice', () => c.other?.other!.box(arg()));
  show('getter call', () => c.i(arg()));
  show('getter call, parentheses', () => (c.i)(arg()));
  show('getter call, implicit', c.implicitGetter);
  show('getter call, extension type', () => c.number(arg()));
  show('getter call, written', () => c.i.call(arg()));
  Future<void> wait(String label, Object f) async {
    log.clear();
    final r = f is Stream ? await f.toList() : await (f as Future);
    print('$label: ${log.join(', ')} => $r');
  }

  await wait('await', waits(c));
  await wait('two awaits', waitsTwice(c));
  await wait('await, receiver', waitsReceiver(Future.value(c)));
  await wait('await, box', waitsBox(c));
  await wait('async*', yields(c));
  show('sync*', () => lazily(c).toList());
}
