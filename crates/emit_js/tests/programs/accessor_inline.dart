// Trivial accessors inlined at their call sites and the repeated reads of a
// final field of `this` kept in a local (production profile,
// `docs/JS-PRODUCAO-VELOCIDADE.md` §16): the answers must be the VM's,
// including where the rule must refuse (an override below the receiver's
// class, an implementation through `implements`, `noSuchMethod`, a mixin,
// evaluation order, closures and constructors).

class State {
  State(this.flags);
  int flags;
  int reads = 0;
  late int late_;
}

const int destroyedBit = 4;
abstract final class Bits {
  static const int attached = 8;
}

abstract class Base {
  Base(int flags) : _s = State(flags) {
    // A body of a superclass constructor calls a method that reads final
    // fields: every initializer list already ran.
    log.add('base sees ${describe()}');
  }

  final State _s;

  int get _flags => _s.flags;
  set _flags(int value) => _s.flags = value;

  bool get destroyed => _flags & destroyedBit != 0;
  int get plain => _s.flags + 0;

  String describe() => 'flags=$_flags destroyed=$destroyed';

  // Empty hooks: `Leaf` keeps the base one, `Odd` overrides one of them.
  void hookA() {}
  void hookB() {}

  void runHooks() {
    hookA();
    hookB();
    log.add('hooks ran');
  }

  void mark(int bit) {
    _flags = _flags | bit;
    _flags |= 1;
  }

  // Forwarders: `visit` checks a flag, `relay` swaps its arguments.
  void visit(String mode) {
    if (_flags & Bits.attached != 0) run(mode);
  }

  void relay(String a, String b) => pair(b, a);

  void run(String mode) => log.add('base run $mode');
  void pair(String x, String y) => log.add('pair $x $y');

  int sum() {
    // `_s` read many times, also inside a closure.
    var total = _s.flags + _s.flags;
    final add = () => _s.flags;
    total += add();
    _s.reads++;
    return total + _s.reads;
  }
}

class Leaf extends Base {
  Leaf(int flags)
      : extra = flags * 10,
        super(flags);
  final int extra;

  @override
  String describe() => '${super.describe()} extra=$extra';

  @override
  void run(String mode) => log.add('leaf run $mode $extra');
}

// No `implements`/`noSuchMethod` below it (`Fake` implements `Leaf`).
class Sprout extends Base {
  Sprout(super.flags);
  @override
  void run(String mode) => log.add('sprout run $mode $_flags');
}

// Overrides the forwarder itself below `Base` (not below `Sprout`).
class Twig extends Base {
  Twig() : super(Bits.attached);
  @override
  void visit(String mode) => log.add('twig visit $mode');
}

// Overrides `destroyed` below `Base`: a `Base` receiver may not inline it.
class Odd extends Base {
  Odd() : super(0);
  @override
  void hookB() => log.add('odd hookB');
  @override
  bool get destroyed => true;
}

// Implements the getter's interface without extending its class.
class Fake implements Leaf {
  @override
  dynamic noSuchMethod(Invocation i) => i.isGetter ? false : 'nsm method';
}

mixin Named {
  String get name => 'mixin';
}

class Plain {
  Plain(this.value);
  final String value;
  String get name => value;
  String get shout => '$name!';
}

class WithMixin extends Plain with Named {
  WithMixin() : super('plain');
}

class Box<T> {
  Box(this._value);
  final T _value;
  T get value => _value;
}

class Holder<T> {
  Holder(T v) : box = Box<T>(v);
  final Box<T> box;
  T get value => box.value;
}

class Counter {
  final State state = State(0);
  int get count => state.flags;
  set count(int v) => state.flags = v;

  @pragma('dart2js:never-inline')
  int get kept => state.flags;

  void tick() {}
  int bump() {
    tick();
    count += 1;
    return count;
  }
}

final List<String> log = <String>[];

int calls = 0;
Counter counter() {
  calls++;
  log.add('counter() $calls');
  return theCounter;
}

final Counter theCounter = Counter();

void main() {
  final leaf = Leaf(2);
  print(log.join('\n'));
  print(leaf.describe());
  leaf.mark(destroyedBit);
  print(leaf.describe());
  print(leaf.sum());
  print(leaf.sum());
  print(leaf.plain);

  final List<Base> all = [Leaf(0), Odd()];
  for (final b in all) {
    print('${b is Odd ? 'odd' : 'leaf'} destroyed=${b.destroyed}');
  }

  for (final b in all) {
    b.runHooks();
  }
  print(log.skip(2).join(','));

  final dynamic fake = Fake();
  print(fake.destroyed);
  print(fake.describe());

  final Plain p = WithMixin();
  print(p.name);
  print(p.shout);
  print(Plain('x').shout);

  print(Holder<int>(7).value + 1);
  print(Holder<String>('s').value.length);

  // Receiver with effects: evaluated once, before the value.
  counter().count = counter().count + 5;
  counter().count += 2;
  print('${theCounter.count} ${theCounter.kept} ${theCounter.bump()} calls=$calls');
  print(log.skip(6).join(','));

  // Forwarders written in place: a pure receiver, a receiver with effects
  // (evaluated once), and a receiver whose class has an override.
  final views = <Sprout>[Sprout(Bits.attached), Sprout(0), Sprout(Bits.attached | 1)];
  log.clear();
  for (var i = 0; i < views.length; i++) {
    final mode = 'm$i';
    views[i].visit(mode);
  }
  const picked = 'picked', skipped = 'skipped', a = 'a', b = 'b';
  var picks = 0;
  Sprout pick(int i) {
    picks++;
    return views[i];
  }

  pick(0).visit(picked);
  pick(1).visit(skipped);
  pick(2).relay(a, b);
  final Base twig = Twig();
  twig.visit('t');
  for (final b in all) {
    b.visit('all');
    b.relay('c', 'd');
  }
  print('${log.join(',')} picks=$picks');

  final s = State(3);
  try {
    print(s.late_);
  } on Error catch (e) {
    print('late error ${e is Error}');
  }
}
