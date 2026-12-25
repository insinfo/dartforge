// N117. Every way out of a body gives a value of the declared type: a `dynamic`
// one is tested. The value is an object here, and its field is read: with no
// test, that would read the memory of another object.
import 'dart:async';
import 'dart:collection';

class C {
  final int n;
  const C(this.n);
  C operator +(dynamic x) => x;
  C operator [](dynamic x) => x;
  C operator -() => held;
  C operator ~() {
    return held;
  }

  C call(dynamic x) => x;
  C get getter => held;
  C get block {
    return held;
  }

  static C get static_ => held;
  static C method(dynamic x) => x;
  C generic<T>(dynamic x) => x;
}

dynamic held;
const List<Object?> wrong = <Object?>[
  'text',
  <int>[1],
  1,
  1.5,
  true
];

void t(String name, Object? Function(dynamic) f, [dynamic right = const C(7)]) {
  final out = <String>[];
  for (final dynamic x in <dynamic>[...wrong, null, right]) {
    held = x;
    try {
      out.add('${f(x)}');
    } on TypeError {
      out.add('TypeError');
    } on StateError {
      out.add('StateError');
    }
  }
  print('$name: ${out.join(', ')}');
}

Future<void> later(String name, Future<Object?> Function(dynamic) f,
    [dynamic right = const C(7)]) async {
  final out = <String>[];
  for (final dynamic x in <dynamic>[...wrong, null, right]) {
    held = x;
    try {
      out.add('${await f(x)}');
    } on TypeError {
      out.add('TypeError');
    } on ArgumentError {
      out.add('ArgumentError');
    }
  }
  print('$name: ${out.join(', ')}');
}

class Text {
  @override
  String toString() => held;
}

class Hash {
  @override
  int get hashCode => held;
  @override
  bool operator ==(Object other) => held;
}

class Compared implements Comparable<Compared> {
  @override
  int compareTo(Compared other) => held;
}

class Holder {
  C field = held;
  late C late_ = held;
  late final C final_ = held;
  final C initialized;
  final (C, int) record;
  Holder(dynamic x)
      : initialized = x,
        record = (x, 1);
}

class Super {
  final C c;
  Super(this.c);
  Super.named({required this.c});
}

class Sub extends Super {
  Sub(dynamic x) : super(x);
  Sub.named(dynamic x) : super.named(c: x);
}

class Forwarded extends Super {
  Forwarded(super.c);
}

mixin Mixed {
  C get mixed => held;
  C mixedMethod(dynamic x) => x;
}

class WithMixin with Mixed {}

abstract class Interface {
  C take(dynamic x);
}

class Implementation implements Interface {
  @override
  C take(dynamic x) => x;
}

class Missing implements Interface {
  @override
  dynamic noSuchMethod(Invocation i) => held;
}

class Generic<T> {
  T get getter => held;
  T method(dynamic x) => x;
  T block(dynamic x) {
    return x;
  }

  List<T> list(dynamic x) => [x];
  T Function() closure(dynamic x) => () => x;
  Iterable<T> each(dynamic x) sync* {
    yield x;
  }

  Future<T> later(dynamic x) async => x;
}

enum Kind {
  a;

  C of(dynamic x) => x;
}

extension on int {
  C extended(dynamic x) => x;
  C get extendedGetter => held;
}

extension type E(C c) {
  E.of(dynamic x) : c = x;
  E.primary(dynamic x) : this(x);
  E.other(dynamic x) : this.takes(x);
  E.takes(C x) : c = x;
  E.positional([C? c, dynamic x]) : c = x;
  factory E.made(dynamic x) => x;
  factory E.block(dynamic x) {
    return x;
  }
  static E still(dynamic x) => x;
  C operator +(dynamic x) => x;
  C method(dynamic x) => x;
  E self(dynamic x) => x;
}

extension type G<T>(T v) {
  G.of(dynamic x) : v = x;
  G.primary(dynamic x) : this(x);
  factory G.made(dynamic x) => x;
  T method(dynamic x) => x;
}

class Redirected {
  final C c;
  Redirected(this.c);
  Redirected.one(dynamic x) : this(x);
  Redirected.two(dynamic x) : this.named(c: x);
  Redirected.named({required this.c});
  Redirected.asserted(dynamic x)
      : assert(true),
        c = x;
}

class GenericField<T> {
  final T v;
  GenericField(this.v);
  GenericField.of(dynamic x) : v = x;
  GenericField.one(dynamic x) : this(x);
}

T generic<T>(dynamic x) => x;
C top(dynamic x) => x;
C get topGetter => held;
C nested(dynamic x) {
  C inner() {
    return x;
  }

  return inner();
}

C afterTry(dynamic x) {
  try {
    return x;
  } finally {
    held = null;
  }
}

C fromCatch(dynamic x) {
  try {
    throw 'e';
  } catch (_) {
    return x;
  }
}

C fromSwitch(dynamic x) {
  switch (1) {
    case 1:
      return x;
    default:
      return const C(0);
  }
}

C fromLoop(dynamic x) {
  for (;;) {
    return x;
  }
}

(C, {C b}) records(dynamic x) => (x, b: x);
C? nullable(dynamic x) => x;
FutureOr<C> either(dynamic x) => x;
C Function() returned(dynamic x) => () => x;
C Function(C) functions(dynamic x) => x;

Iterable<C> yields(dynamic x) sync* {
  yield x;
}

Iterable<C> yieldsEach(dynamic x) sync* {
  yield* x;
}

Stream<C> streams(dynamic x) async* {
  yield x;
}

Stream<C> streamsEach(dynamic x) async* {
  yield* x;
}

Future<C> asynchronous(dynamic x) async => x;
Future<C> asynchronousTry(dynamic x) async {
  try {
    await null;
    return x;
  } finally {
    await null;
  }
}

Future<void> main() async {
  const c = C(0);
  t('operator +', (x) => (c + x).n);
  t('operator []', (x) => c[x].n);
  t('operator -', (x) => (-c).n);
  t('operator ~', (x) => (~c).n);
  t('call', (x) => c(x).n);
  t('getter', (x) => c.getter.n);
  t('getter, block', (x) => c.block.n);
  t('static getter', (x) => C.static_.n);
  t('static method', (x) => C.method(x).n);
  t('generic method', (x) => c.generic<int>(x).n);
  t('toString', (x) => 'a${Text()}', 'right');
  t('hashCode', (x) => <Object>{Hash()}.length);
  t('hashCode, right', (x) => Hash().hashCode + 1, 4);
  t('operator ==', (x) => Hash() == c, true);
  t('compareTo', (x) => ([Compared(), Compared()]..sort()).length, 4);

  t('field', (x) => Holder(c).field.n);
  t('late field', (x) {
    held = c;
    final h = Holder(c);
    held = x;
    return h.late_.n;
  });
  t('late final field', (x) {
    held = c;
    final h = Holder(c);
    held = x;
    return h.final_.n;
  });
  t('initializer', (x) {
    held = c;
    return Holder(x).initialized.n;
  });
  t('super argument', (x) => Sub(x).c.n);
  t('named super argument', (x) => Sub.named(x).c.n);
  t('super parameter', (x) => Forwarded(x).c.n);
  t('mixin getter', (x) => WithMixin().mixed.n);
  t('mixin method', (x) => WithMixin().mixedMethod(x).n);
  t('through an interface', (x) {
    final Interface i = Implementation();
    return i.take(x).n;
  });
  t('noSuchMethod', (x) {
    final Interface i = Missing();
    return i.take(x).n;
  });
  t('class argument, getter', (x) => Generic<C>().getter.n);
  t('class argument, method', (x) => Generic<C>().method(x).n);
  t('class argument, block', (x) => Generic<C>().block(x).n);
  t('class argument, list', (x) => Generic<C>().list(x)[0].n);
  t('class argument, closure', (x) => Generic<C>().closure(x)().n);
  t('class argument, yield', (x) => Generic<C>().each(x).first.n);
  t('enum method', (x) => Kind.a.of(x).n);
  t('extension method', (x) => 1.extended(x).n);
  t('extension getter', (x) => 1.extendedGetter.n);
  t('extension type', (x) => E.of(x).c.n);
  t('extension type, primary', (x) => E.primary(x).c.n);
  t('extension type, primary called', (x) => E(x).c.n);
  t('extension type, other', (x) => E.other(x).c.n);
  t('extension type, argument', (x) => E.takes(x).c.n);
  t('extension type, optional', (x) => E.positional(null, x).c.n);
  t('extension type, factory', (x) => E.made(x).c.n);
  t('extension type, factory block', (x) => E.block(x).c.n);
  t('extension type, static', (x) => E.still(x).c.n);
  t('extension type, operator', (x) => (E(c) + x).n);
  t('extension type, tear-off', (x) => (E.of)(x).c.n);
  t('extension type, primary tear-off', (x) {
    final dynamic f = E.new;
    return (f(x) as C).n;
  });
  t('generic extension type', (x) => G<C>.of(x).v.n);
  t('generic extension type, primary', (x) => G<C>.primary(x).v.n);
  t('generic extension type, factory', (x) => G<C>.made(x).v.n);
  t('generic extension type, method', (x) => G<C>(c).method(x).n);
  t('redirecting constructor', (x) => Redirected.one(x).c.n);
  t('redirecting constructor, named', (x) => Redirected.two(x).c.n);
  t('constructor with an assertion', (x) => Redirected.asserted(x).c.n);
  t('constructor of a generic class', (x) => GenericField<C>.of(x).v.n);
  t('redirecting constructor of a generic class',
      (x) => GenericField<C>.one(x).v.n);
  t('extension type, method', (x) => E(c).method(x).n);
  t('extension type, itself', (x) => E(c).self(x).c.n);

  t('function', (x) => top(x).n);
  t('function argument', (x) => generic<C>(x).n);
  t('top-level getter', (x) => topGetter.n);
  t('local function', (x) => nested(x).n);
  t('finally', (x) => afterTry(x).n);
  t('catch', (x) => fromCatch(x).n);
  t('switch', (x) => fromSwitch(x).n);
  t('loop', (x) => fromLoop(x).n);
  t('record', (x) => records(x).$1.n + records(x).b.n);
  t('nullable', (x) => nullable(x)?.n);
  t('FutureOr', (x) => (either(x) as C).n);
  t('returned closure', (x) => returned(x)().n);
  t('returned function', (x) => functions(x)(c).n, (C c) => const C(8));
  t('tear-off', (x) {
    final C Function(dynamic) f = top;
    return f(x).n;
  });
  t('tear-off of a method', (x) {
    final C Function(dynamic) f = Implementation().take;
    return f(x).n;
  });
  t('called as dynamic', (x) {
    final dynamic f = top;
    return f(x).n;
  });
  t('Function.apply', (x) => Function.apply(top, <dynamic>[x]).n);
  t('closure', (x) {
    final C Function() f = () => x;
    return f().n;
  });
  t('closure, block', (x) {
    final C Function() f = () {
      return x;
    };
    return f().n;
  });
  t('closure, generic', (x) {
    T f<T>() => x;
    return f<C>().n;
  });

  // The library calls these closures.
  t('map', (x) => <int>[1].map<C>((_) => x).first.n);
  t('expand', (x) => <int>[1].expand<C>((_) => x).first.n, const <C>[C(7)]);
  t('fold', (x) => <int>[1].fold<C>(c, (_, _2) => x).n);
  t('reduce', (x) => <C>[c, c].reduce((_, _2) => x).n);
  t('firstWhere', (x) => <C>[].firstWhere((_) => true, orElse: () => x).n);
  t('where', (x) => <C>[c].where((_) => x).length, true);
  t('sort', (x) => (<C>[c, c]..sort((_, _2) => x)).length, 1);
  t('putIfAbsent', (x) => <int, C>{}.putIfAbsent(1, () => x).n);
  t('update', (x) => <int, C>{1: c}.update(1, (_) => x).n);
  t('List.generate', (x) => List<C>.generate(1, (_) => x)[0].n);
  t('List.filled', (x) => List<C>.filled(1, x)[0].n);
  t('List.from', (x) => List<C>.from(<dynamic>[x])[0].n);
  t('Iterable.generate', (x) => Iterable<C>.generate(1, (_) => x).first.n);
  t('Map.fromEntries', (x) {
    return Map<int, C>.fromEntries([MapEntry<int, C>(1, x)])[1]!.n;
  });
  t('Map.map',
      (x) => <int, C>{1: c}.map((k, v) => MapEntry<int, C>(1, x))[1]!.n);
  t('cast', (x) => <dynamic>[x].cast<C>()[0].n);
  t('Queue', (x) => (Queue<C>()..add(x)).first.n);
  t('HashMap, equals', (x) {
    final m = HashMap<int, int>(equals: (a, b) => x, hashCode: (a) => 1);
    m[1] = 1;
    return m[2];
  }, true);
  t('HashMap, hashCode', (x) {
    final m = HashMap<int, int>(equals: (a, b) => true, hashCode: (a) => x);
    m[1] = 1;
    return m[2];
  }, 3);
  t('runZoned', (x) => runZoned<C>(() => x).n);
  t('Zone.run', (x) => Zone.current.run<C>(() => x).n);
  t('Zone.runUnary', (x) => Zone.current.runUnary<C, int>((_) => x, 1).n);
  t('replaceAllMapped', (x) => 'a'.replaceAllMapped('a', (_) => x), 'right');
  t('Expando', (x) {
    final e = Expando<C>();
    e[c] = x;
    return e[c]?.n;
  });
  t('Finalizer', (x) {
    Finalizer<C>((C c) => print(c.n)).attach(c, x);
    return 'attached';
  });
  t('WeakReference', (x) => WeakReference<C>(x).target!.n);

  t('yield', (x) => yields(x).first.n);
  t('yield*', (x) => yieldsEach(x).first.n, const <C>[C(7)]);
  t('yield*, elements', (x) => yieldsEach(<dynamic>[x]).first.n);
  await later('async', (x) async => (await asynchronous(x)).n);
  await later('async, finally', (x) async => (await asynchronousTry(x)).n);
  await later(
      'async, class argument', (x) async => (await Generic<C>().later(x)).n);
  await later('async, future of dynamic',
      (x) async => (await asynchronous(Future<dynamic>.value(x))).n);
  await later('async closure', (x) async {
    final Future<C> Function() f = () async => x;
    return (await f()).n;
  });
  await later('async*', (x) async => (await streams(x).first).n);
  await later('async*, yield*', (x) async => (await streamsEach(x).first).n,
      Stream<C>.fromIterable(const <C>[C(7)]));
  await later('Future', (x) async => (await Future<C>(() => x)).n);
  await later('Future.sync', (x) async => (await Future<C>.sync(() => x)).n);
  await later('Future.value', (x) async => (await Future<C>.value(x)).n,
      Future<C>.value(const C(7)));
  await later(
      'Future.microtask', (x) async => (await Future<C>.microtask(() => x)).n);
  await later('Future.delayed',
      (x) async => (await Future<C>.delayed(Duration.zero, () => x)).n);
  await later('then', (x) async {
    return (await Future<int>.value(1).then<C>((_) => x)).n;
  });
  await later('catchError', (x) async {
    return (await Future<C>.error('e').catchError((_) => x)).n;
  });
  await later('timeout', (x) async {
    final f = Completer<C>().future;
    return (await f.timeout(Duration.zero, onTimeout: () => x)).n;
  });
  await later('Completer', (x) async {
    final c = Completer<C>()..complete(x);
    return (await c.future).n;
  });
  await later('Stream.map', (x) async {
    return (await Stream<int>.value(1).map<C>((_) => x).first).n;
  });
  await later('Stream.asyncMap', (x) async {
    return (await Stream<int>.value(1).asyncMap<C>((_) => x).first).n;
  });
  await later('Stream.firstWhere', (x) async {
    return (await Stream<C>.empty().firstWhere((_) => true, orElse: () => x)).n;
  });
}
