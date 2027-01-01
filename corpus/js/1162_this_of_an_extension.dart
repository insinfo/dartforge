// The `this` of an extension, and of an extension type, is an object seen through
// a type whose arguments may be wider than its own.
class Box<T> {
  void Function(T) field;
  Box(this.field);
  void Function(T) get getter => field;
  void Function(T) method() => field;
  void Function(T) make<U>(U value) => field;
  void Function<U>(T, U) generic() => <U>(T a, U b) {};
  U same<U extends T>(U value) => value;
  List<U> none<U extends T>() => <U>[];
  void put(T value) => field(value);
}

extension On on Box<num> {
  Object? bareField() => field;
  Object? thisField() => this.field;
  Object? bareGetter() => getter;
  Object? thisGetter() => this.getter;
  Object? bareMethod() => method();
  Object? thisMethod() => this.method();
  Object? bareTear() => method;
  Object? thisTear() => this.method;
  Object? bareMake() => make<int>(1);
  Object? thisMake() => this.make<int>(1);
  void callField() => field(1);
  void callThisField() => this.field(1);
  void callGetter() => getter(1);
  void callThisGetter() => this.getter(1);
  Object? bareSame() => same<num>(1);
  Object? thisSame() => this.same<num>(1);
  Object? bareNone() => none<num>();
  Object? thisNone() => this.none<num>();
  Object? bareNoneTear() => none;
  Object? thisNoneTear() => this.none;
  void barePut() => put(1.5);
  void thisPut() => this.put(1.5);
  Object? inClosure() => [1].map((_) => field).toList();
  void Function(num) Function(String) instantiated() => make;
  void Function(num) Function(String) thisInstantiated() => this.make;
  void Function(num, int) result() => generic();
}

extension Of<X> on Box<X> {
  Object? own() => field;
  Object? ownResult() => method();
  void Function(X, int) ownGeneric() => generic();
  void ordered(X Function(int) argument) => getter(argument(1));
  void thisOrdered(X Function(int) argument) => this.getter(argument(2));
}

extension type Narrow(Box<int> box) implements Box<num> {
  Object? bareField() => field;
  Object? thisField() => this.field;
  Object? bareMethod() => method();
  Object? thisMethod() => this.method();
  void callField() => field(1);
  void callThisGetter() => this.getter(1);
  Object? bareSame() => same<num>(1);
  Object? thisSame() => this.same<num>(1);
  void Function(num) Function(String) instantiated() => make;
  void Function(num, int) result() => generic();
}

extension type Again(Narrow narrow) implements Narrow {
  Object? again() => field;
}

/// An extension on an extension type sees the object by what the type shows.
extension OnNarrow on Narrow {
  Object? onField() => field;
  Object? onThisField() => this.field;
  Object? onMethod() => method();
  Object? onThisMethod() => this.method();
  void onCallField() => field(1);
  void onCallThisGetter() => this.getter(1);
  Object? onTear() => method;
  Object? onSame() => same<num>(1);
  Object? onThisSame() => this.same<num>(1);
  void Function(num) Function(String) onInstantiated() => make;
  void Function(num) Function(String) onThisInstantiated() => this.make;
  void onWrite() {
    field = (num x) {};
  }
}

/// Members of the extension type itself: static functions, which check nothing.
extension type Own<T>(List<T> list) {
  void Function(T) get adder => list.add;
  void Function(T) make<U>(U value) => list.add;
  U same<U extends T>(U value) => value;
  Object? bare() => adder;
  void Function(T) Function(int) instantiated() => make;
}

class Sub extends Box<int> {
  Sub(super.field);
}

extension type OfSub(Sub sub) implements Box<num> {}

class Cells<T> {
  T first;
  late T last;
  T? _second;
  Cells(this.first);
  set second(T value) => _second = value;
  void put(T value) => first = value;
}

T give<T>(Object? value) => value as T;

extension Write on Cells<Object> {
  void bare() {
    first = 1.5;
  }

  void dotted() {
    this.first = 1.5;
  }

  void late_() {
    last = 1.5;
  }

  void setter() {
    second = 1.5;
  }

  void each() {
    for (first in <Object>[1.5]) {}
  }

  void ifNull() {
    last = 'b';
    this.last = first;
    first = give<Object>(2);
  }

  void method() {
    put(1.5);
  }

  void cascade() {
    this..first = 1.5;
  }

  void closure() {
    void run() => first = 1.5;
    run();
  }

  void right() {
    first = 'c';
    this.first = '$first!';
    last = first;
    second = last;
  }
}

extension type Half(Cells<int> cells) implements Cells<num> {
  void bare() {
    first = 1.5;
  }

  void dotted() {
    this.first = 1.5;
  }

  void plus() {
    first += 0.5;
  }

  void right() {
    first = 2;
    first += 1;
    this.first++;
  }
}

Object? bound<B extends Box<num>>(B b) {
  final void Function(num) Function(String) f = b.make;
  return f;
}

Object? promoted<B>(B b) {
  if (b is Box<num>) {
    final void Function(num) Function(String) f = b.make;
    return f;
  }
  return null;
}

void fromNarrow(Narrow n) {
  final f = n.field;
  f(1);
}

void resultOfNarrow(Narrow n) {
  final f = n.method();
  f(1);
}

int argument(int i) {
  print('argument $i');
  return i;
}

class Order extends Box<num> {
  Order() : super((value) => print('value $value'));
  @override
  void Function(num) get getter {
    print('getter');
    return field;
  }
}

void step(String name, Object? Function() run) {
  try {
    run();
    print('$name: done');
  } on TypeError {
    print('$name: error');
  }
}

void boxes(String name, Box<num> box) {
  step('$name field', box.bareField);
  step('$name this.field', box.thisField);
  step('$name getter', box.bareGetter);
  step('$name this.getter', box.thisGetter);
  step('$name method', box.bareMethod);
  step('$name this.method', box.thisMethod);
  step('$name tear-off', box.bareTear);
  step('$name this tear-off', box.thisTear);
  step('$name generic method', box.bareMake);
  step('$name this generic method', box.thisMake);
  step('$name call field', () {
    box.callField();
    return null;
  });
  step('$name call this.field', () {
    box.callThisField();
    return null;
  });
  step('$name call getter', () {
    box.callGetter();
    return null;
  });
  step('$name call this.getter', () {
    box.callThisGetter();
    return null;
  });
  step('$name bound', box.bareSame);
  step('$name this bound', box.thisSame);
  step('$name no argument', box.bareNone);
  step('$name this no argument', box.thisNone);
  step('$name bound tear-off', box.bareNoneTear);
  step('$name this bound tear-off', box.thisNoneTear);
  step('$name put', () {
    box.barePut();
    return null;
  });
  step('$name this put', () {
    box.thisPut();
    return null;
  });
  step('$name closure', box.inClosure);
  step('$name instantiated', box.instantiated);
  step('$name this instantiated', box.thisInstantiated);
  step('$name result', box.result);
  step('$name own', box.own);
  step('$name own result', box.ownResult);
  step('$name own generic', box.ownGeneric);
  step('$name type variable', () => bound(box));
  step('$name promoted', () => promoted(box));
}

void narrow(String name, Narrow n) {
  step('$name field', n.bareField);
  step('$name this.field', n.thisField);
  step('$name method', n.bareMethod);
  step('$name this.method', n.thisMethod);
  step('$name call field', () {
    n.callField();
    return null;
  });
  step('$name call this.getter', () {
    n.callThisGetter();
    return null;
  });
  step('$name bound', n.bareSame);
  step('$name this bound', n.thisSame);
  step('$name instantiated', n.instantiated);
  step('$name result', n.result);
  step('$name from outside', () {
    fromNarrow(n);
    return null;
  });
  step('$name result outside', () {
    resultOfNarrow(n);
    return null;
  });
  step('$name again', Again(n).again);
  step('$name extension field', n.onField);
  step('$name extension this.field', n.onThisField);
  step('$name extension method', n.onMethod);
  step('$name extension this.method', n.onThisMethod);
  step('$name extension call field', () {
    n.onCallField();
    return null;
  });
  step('$name extension call this.getter', () {
    n.onCallThisGetter();
    return null;
  });
  step('$name extension tear-off', n.onTear);
  step('$name extension bound', n.onSame);
  step('$name extension this bound', n.onThisSame);
  step('$name extension instantiated', n.onInstantiated);
  step('$name extension this instantiated', n.onThisInstantiated);
  step('$name extension write', () {
    n.onWrite();
    return null;
  });
}

void cells(String name, Cells<Object> c, void Function(Cells<Object>) write) {
  c.first = 'a';
  try {
    write(c);
    print('$name: written ${c.first} ${c._second}');
  } on TypeError {
    print('$name: error ${c.first} ${c._second}');
  }
}

void half(String name, void Function(Half) write) {
  final c = Cells<int>(1);
  try {
    write(Half(c));
    print('$name: written ${c.first}');
  } on TypeError {
    print('$name: error ${c.first}');
  }
}

/// An object with `call`: a call of it runs that method, whose result is checked,
/// whatever expression gives the object.
class Callable<A> {
  void Function(A) call(int unused) => (A x) {};
  Object? own() => this(0);
}

class IntCallable extends Callable<int> {}

class Overriding extends Callable<int> {
  @override
  void Function(int) call(int unused) => (int x) {};
}

/// Shows the `call` of the class that it implements, and not the one of its
/// representation.
extension type Shown(Overriding callable) implements Callable<num> {
  Object? inside() => this(0);
}

extension OnShown on Shown {
  Object? outside() => this(0);
}

class Holder<T> {
  Holder(this.field, this.generic);
  final Callable<T> field;
  Callable<T> get getter => field;
  R Function<R>(T, R) generic;
  static Callable<num>? shared;
}

Callable<num> callable() => Callable<int>();

extension OnCallable on Callable<num> {
  Object? inside() => this(0);
  Object? named() => this.call(0);
  Object? bare() => call(0);
}

extension type Called(Callable<num> callable) implements Callable<num> {
  Object? inside() => this(0);
}

/// Its own `call` is a static function.
extension type OwnCall<T>(List<T> list) {
  void Function(T) call(int unused) => list.add;
  Object? inside() => this(0);
}

extension OnHolder on Holder<num> {
  Object? inField() => field(0);
  Object? inGetter() => getter(0);
  Object? thisField() => this.field(0);
  Object? instantiated() {
    final num Function(num, num) f = generic;
    return f;
  }

  Object? thisInstantiated() {
    final num Function(num, num) f = this.generic;
    return f;
  }
}

Object? callBounded<C extends Callable<num>>(C c) => c(0);

Object? callPromoted<C>(C c) => c is Callable<num> ? c(0) : null;

Object? callNested<C extends Callable<num>, D extends C>(D d) => d(0);

Object? callElement<C extends Callable<num>>(List<C> c) => c[0](0);

Object? callCast(Object o) {
  o as Callable<num>;
  return o(0);
}

/// Promoted to what the object is: the result has the type it shows.
Object? callNarrowed(Callable<num> c) {
  c as Callable<int>;
  return c(0);
}

Object? readNarrowed(Box<num> b) {
  b as Box<int>;
  return b.field;
}

class Held<C extends Callable<num>> {
  final C item;
  final Object _any;
  final Callable<num> _shown;
  Held(this.item)
      : _any = item,
        _shown = item;
  C get getter => item;
  Object? inside() => item(0);
  Object? thisInside() => this.item(0);
  Object? fromGetter() => getter(0);
  Object? other(Held<C> held) => held.item(0);
  Object? promoted() => _any is Callable<num> ? _any(0) : null;
  Object? narrowed() => _shown is Callable<int> ? _shown(0) : null;
  Object? record((C, {C named}) r) => r.$1(0);
  Object? recordNamed((C, {C named}) r) => r.named(0);
}

extension OnHeld<C extends Callable<num>> on Held<C> {
  C get shown => item;
  Object? fromExtension() => shown(0);
}

extension type Kept<C extends Callable<num>>(C value) {
  Object? inside() => value(0);
}

C sameObject<C>(C value) => value;

Object? callResult<C extends Callable<num>>(C c) => sameObject(c)(0);

Object? callNullAware<C extends Callable<num>>(List<C>? c) => c?[0](0);

void holder(String name, Holder<num> h) {
  step('$name field', () => h.field(0));
  step('$name getter', () => h.getter(0));
  step('$name extension field', h.inField);
  step('$name extension getter', h.inGetter);
  step('$name extension this.field', h.thisField);
  step('$name generic', h.instantiated);
  step('$name this generic', h.thisInstantiated);
}

void calls(String name, Callable<num> c) {
  final Callable<num>? n = c;
  Holder.shared = c;
  step('$name local', () => c(0));
  step('$name call', () => c.call(0));
  step('$name null aware', () => n?.call(0));
  step('$name own', c.own);
  step('$name static', () => Holder.shared!(0));
  step('$name parenthesized', () => (c)(0));
  step('$name bound', () => callBounded(c));
  step('$name promoted', () => callPromoted<Object>(c));
  step('$name nested bound', () => callNested<Callable<num>, Callable<num>>(c));
  step('$name element of a bound', () => callElement<Callable<num>>([c]));
  step('$name cast', () => callCast(c));
  final held = Held<Callable<num>>(c);
  step('$name field of a bound', held.inside);
  step('$name this field of a bound', held.thisInside);
  step('$name getter of a bound', held.fromGetter);
  step('$name other field of a bound', () => held.other(held));
  step('$name promoted field', held.promoted);
  step('$name narrowed field', held.narrowed);
  step('$name record of a bound', () => held.record((c, named: c)));
  step('$name named record of a bound', () {
    return held.recordNamed((c, named: c));
  });
  step('$name extension of a bound', held.fromExtension);
  step('$name kept', Kept<Callable<num>>(c).inside);
  step('$name result of a bound', () => callResult(c));
  step('$name null aware of a bound', () => callNullAware([c]));
  step('$name tear-off', () => (c.call)(0));
  step('$name implicit tear-off', () {
    final void Function(num) Function(int) f = c;
    return f(0);
  });
  step('$name dynamic', () => (c as dynamic)(0));
  step('$name extension this', c.inside);
  step('$name extension this.call', c.named);
  step('$name extension call', c.bare);
  step('$name extension type', () => Called(c)(0));
  step('$name extension type this', Called(c).inside);
  step('$name element', () => <Callable<num>>[c][0](0));
}

void main() {
  boxes('right', Box<num>((value) {}));
  boxes('narrow', Box<int>((value) {}));
  narrow('type', Narrow(Box<int>((value) {})));
  narrow('type with a wider function', Narrow(Box<int>((num value) {})));
  step('superclass', () {
    final void Function(num) Function(String) f = OfSub(Sub((i) {})).make;
    return f;
  });
  final Own<num> own = Own<int>(<int>[]);
  step('own getter', () => own.adder);
  step('own bare getter', own.bare);
  step('own method', () => own.make<int>(1));
  step('own bound', () => own.same<num>(1.5));
  step('own instantiated', own.instantiated);
  step('own instantiated outside', () {
    final void Function(num) Function(int) f = own.make;
    return f;
  });
  Order().ordered(argument);
  Order().thisOrdered(argument);
  for (final (name, write) in [
    ('bare', (Cells<Object> c) => c.bare()),
    ('this', (Cells<Object> c) => c.dotted()),
    ('late', (Cells<Object> c) => c.late_()),
    ('setter', (Cells<Object> c) => c.setter()),
    ('each', (Cells<Object> c) => c.each()),
    ('steps', (Cells<Object> c) => c.ifNull()),
    ('method', (Cells<Object> c) => c.method()),
    ('cascade', (Cells<Object> c) => c.cascade()),
    ('closure', (Cells<Object> c) => c.closure()),
    ('right', (Cells<Object> c) => c.right()),
  ]) {
    cells('String $name', Cells<String>('a'), write);
    cells('Object $name', Cells<Object>('a'), write);
  }
  half('half', (h) => h.bare());
  half('half this', (h) => h.dotted());
  half('half plus', (h) => h.plus());
  half('half right', (h) => h.right());
  calls('wide', Callable<num>());
  calls('int', Callable<int>());
  calls('subclass', IntCallable());
  calls('override', Overriding());
  step('narrowed', () => callNarrowed(Callable<int>()));
  step('narrowed read', () => readNarrowed(Box<int>((value) {})));
  final shown = Shown(Overriding());
  step('shown', () => shown(0));
  step('shown call', () => shown.call(0));
  step('shown this', shown.inside);
  step('shown extension this', shown.outside);
  step('result', () => callable()(0));
  final OwnCall<num> ownCall = OwnCall<int>(<int>[]);
  step('own call', () => ownCall(0));
  step('own call this', ownCall.inside);
  holder('wide', Holder<num>(Callable<num>(), <R>(a, b) => b));
  holder('inner', Holder<num>(Callable<int>(), <R>(a, b) => b));
  holder('both', Holder<int>(Callable<int>(), <R>(a, b) => b));
}
