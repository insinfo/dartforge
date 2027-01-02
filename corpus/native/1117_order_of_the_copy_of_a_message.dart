import 'dart:async';
import 'dart:ffi';
import 'dart:isolate';
import 'dart:typed_data';

bool armed = false;
final log = <String>[];

class Key {
  Key(this.name);

  final String name;

  @override
  int get hashCode {
    if (armed) log.add(name);
    return 42;
  }
}

class Box {
  Box(this.x);

  final Object? x;
}

class Two {
  Two(this.a, this.b);

  final Object? a;
  final Object? b;
}

class Derived extends Box {
  Derived(this.b, Object? a) : super(a);

  final Object? b;
}

class Method {
  Method(this.x);

  final Object x;

  Object call() => x;
  Object closure() => () => x;
  Object self() => () => this;
  Object with_(Object a) => () => [x, a];
  T generic<T>(T v) => v;
}

extension on Box {
  Object tear() => this;
}

class Pair {
  final a = {Key('a1'): 1}, b = {Key('b1'), Key('b2')};
  final List<Object> c = [
    {Key('c1')}
  ];
}

Object hold(Object a) => () => a;
Object hold2(Object a, Object b) => () => [a, b];
Object twice(Object a) => () => () => a;
Object later(Object a) => () async => a;
Object parameter(Object a) => ([Object? b]) => b ?? a;

Object cell(Object a) {
  var x = a;
  return () => x = [x];
}

Object cellAndValue(Object a, Object b) {
  var x = a;
  return () {
    x = [x];
    return b;
  };
}

Object written(Object a) {
  late final Object x;
  x = a;
  return () => x;
}

// The variables of a closure go in the order of their declarations, not of their uses.
Object reversed(Object a, Object b) => () => [b, a];
Object nested(Object a, Object b) => () => () => [b, a];

Object scopes(Object a, Object b) {
  for (final inner in [b]) {
    return () => [inner, a];
  }
  return 0;
}

Object changed(Object a, Object b) {
  a = a;
  final result = () => [b, a];
  b = b;
  return result;
}

Object lateLast(Object a, Object b) {
  late final Object x;
  x = b;
  return () => [x, a];
}

// The initializer, which nothing ran yet, reads the first variable.
Object lateInitializer(Object a, Object b) {
  late final x = [a];
  return () => [x, b];
}

Object shadowed(Object a, Object b) {
  late final x = [a];
  {
    final a = b;
    return () => [x, a];
  }
}

Object pattern(Object a, Object b) {
  final (x, y) = (a, b);
  return () => [y, x];
}

Object inFunction(Object a, Object b) {
  final f = () {
    Object use() => () => [b, a];
    return use();
  };
  return f();
}

// The variables of a loop or of a function are one scope, whose variables come one turn before
// those of the scope outside it. A block, a pattern and a `catch` open none.
Object forIn(Object a, Object b) {
  for (final i in [b]) {
    return () => [i, a];
  }
  return 0;
}

Object forInOther(Object a, Object b) {
  for (final i in [b]) {
    return () => [a, i];
  }
  return 0;
}

Object forLoop(Object a, Object b) {
  for (var i = b;;) {
    return () => [a, i];
  }
}

Object whileLoop(Object a, Object b) {
  while (true) {
    final i = b;
    return () => [a, i];
  }
}

Object doLoop(Object a, Object b) {
  do {
    final i = b;
    return () => [a, i];
  } while (true);
}

Object element(Object a, Object b) => [for (final i in [b]) () => [a, i]].first;

Object elementFor(Object a, Object b) =>
    [for (var i = b, n = 0; n < 1; n++) () => [a, i]].first;

Object inLocalFunction(Object a, Object b) {
  Object g(Object b) => () => [a, b];
  return g(b);
}

Object nestedLambda(Object a, Object b) => ((Object b) => () => [a, b])(b);

Object block(Object a, Object b) {
  {
    final i = b;
    return () => [i, a];
  }
}

Object ifCase(Object a, Object b) {
  if (b case final i) {
    return () => [i, a];
  }
  return 0;
}

Object switchCase(Object a, Object b) {
  switch (b) {
    case final i:
      return () => [i, a];
  }
}

Object caught(Object a, Object b) {
  try {
    throw b;
  } catch (i) {
    return () => [i, a];
  }
}

Object three(Object a, Object b, Object c) {
  for (final i in [b]) {
    for (final j in [c]) {
      return () => [a, i, j];
    }
  }
  return 0;
}

Object threeMixed(Object a, Object b, Object c) {
  for (final i in [b]) {
    return ((Object j) => () => [a, i, j])(c);
  }
  return 0;
}

Object twoAndTwo(Object a, Object b, Object c, Object d) {
  for (final (i, j) in [(c, d)]) {
    return () => [b, j, a, i];
  }
  return 0;
}

class Holder {
  final Object mine;
  Holder(this.mine);
  Object inLoop(Object b) {
    for (final i in [b]) {
      return () => [i, this];
    }
    return 0;
  }
  Object inClosure(Object b) => ((Object b) => () => [b, mine])(b);
}

Future<Object> inAsync(Object a, Object b) async {
  for (final i in [b]) {
    await null;
    return () => [a, i];
  }
  return 0;
}

Object asyncClosure(Object a, Object b) {
  for (final i in [b]) {
    return () async => [a, i];
  }
  return 0;
}

Object changedInLoop(Object a, Object b) {
  for (var i in [b]) {
    i = b;
    a = a;
    return () => [a, i];
  }
  return 0;
}

Object lateIn(Object a, Object b) {
  for (final i in [b]) {
    late final x = [a, i];
    return () => x;
  }
  return 0;
}

Object generic<T>(T a, T b) {
  for (final i in [b]) {
    return () => <T>[a, i];
  }
  return 0;
}

Object elementDeep(Object a, Object b, Object c) => [
      for (final i in [b])
        for (final j in [c]) () => [a, i, j]
    ].first;

// What is around the closure: an initializer of a `late` variable is one scope more, wherever
// it runs, and what a `for-in` goes through is outside the loop.
Object lateInLoop(Object a, Object b) {
  late final Object x = switch (b) { final i => () => [a, i] };
  for (;;) {
    return x;
  }
}

Object lateOutside(Object a, Object b) {
  late final Object x = switch (b) { final i => () => [a, i] };
  return x;
}

Object lateInClosure(Object a, Object b) {
  late final Object x = switch (b) { final i => () => [a, i] };
  return (() => x)();
}

Object lateOfLoop(Object a, Object b) {
  for (final c in [b]) {
    late final Object x = switch (c) { final i => () => [a, i] };
    return (() => x)();
  }
  return 0;
}

Object iterable(Object a, Object b) {
  for (final y in [switch (b) { final i => () => [a, i] }]) {
    return y;
  }
  return 0;
}

Object iterableOfList(Object a, Object b) => [
      for (final y in [switch (b) { final i => () => [a, i] }]) y
    ].first;

Object init(Object a, Object b) {
  for (Object y = switch (b) { final i => () => [a, i] };;) {
    return y;
  }
}

Object condition(Object a, Object b) {
  Object? r;
  while ((r = switch (b) { final i => () => [a, i] }) is! int) {
    return r!;
  }
  return 0;
}

Object doCondition(Object a, Object b) {
  Object? r;
  do {} while ((r = switch (b) { final i => () => [a, i] }) is int);
  return r!;
}

Object update(Object a, Object b) {
  Object? r;
  for (var n = 0; n < 1; n++, r = switch (b) { final i => () => [a, i] }) {}
  return r!;
}

Object bodyBlock(Object a, Object b) {
  for (;;) {
    {
      if (b case final i) return () => [a, i];
    }
  }
}

Future<Object> awaitFor(Object a, Object b) async {
  await for (final i in Stream.value(b)) {
    return () => [a, i];
  }
  return 0;
}

Future<Object> awaitForStream(Object a, Object b) async {
  await for (final y in Stream.value(switch (b) { final i => () => [a, i] })) {
    return y;
  }
  return 0;
}

Iterable<Object> generator(Object a, Object b) sync* {
  for (final i in [b]) {
    yield () => [a, i];
  }
}

class Made {
  Made(Object a, Object b) : x = [for (final i in [b]) () => [a, i]].first, y = switch (b) { final i => () => [a, i] };
  final Object x, y;
}

final pairs = <String, Object Function(Object, Object)>{
  'used in order': hold2,
  'used in the other order': reversed,
  'in a closure': nested,
  'changed': changed,
  'late': lateLast,
  'late with an initializer': lateInitializer,
  'of a pattern': pattern,
  'in a function of a closure': inFunction,
};

final scoped = <String, Object Function(Object, Object)>{
  'for-in': forIn,
  'for-in, the other order': forInOther,
  'for': forLoop,
  'while': whileLoop,
  'do': doLoop,
  'for-in of a list': element,
  'for of a list': elementFor,
  'local function': inLocalFunction,
  'closure': nestedLambda,
  'block': block,
  'if-case': ifCase,
  'switch': switchCase,
  'catch': caught,
  'this and a loop': (a, b) => Holder(a).inLoop(b),
  'this and a closure': (a, b) => Holder(a).inClosure(b),
  'changed in a loop': changedInLoop,
  'late in a loop': lateIn,
  'generic': generic,
  'async closure': asyncClosure,
  'initializer read in a loop': lateInLoop,
  'initializer': lateOutside,
  'initializer read in a closure': lateInClosure,
  'initializer in a loop': lateOfLoop,
  'what a for-in goes through': iterable,
  'the same in a list': iterableOfList,
  'start of a loop': init,
  'condition of a while': condition,
  'condition of a do': doCondition,
  'update of a loop': update,
  'block in a loop': bodyBlock,
  'sync*': (a, b) => generator(a, b).first,
  'loop in an initializer of a field': (a, b) => Made(a, b).x,
  'initializer of a field': (a, b) => Made(a, b).y,
};

Map<Key, int> keyed(String name) => {Key(name): 1};

final port = RawReceivePort();
final library = DynamicLibrary.process();

String named(Object e) {
  // The first line, without the way to the object, which can name others.
  for (final text in ['$e'.split('\n').first, '$e']) {
    for (final name in ['ReceivePort', 'DynamicLibrary', 'Finalizer', 'Transferable']) {
      if (text.contains(name)) return name;
    }
  }
  return '$e';
}

void refusals() {
  final used = TransferableTypedData.fromList([Uint8List(1)])..materialize();
  final messages = <String, Object>{
    'root': port,
    'library, port': [library, port],
    'port, library': [port, library],
    'port, library, port': [port, library, port],
    'a list that cannot change': List<Object>.unmodifiable([library, port]),
    'fields': Two(library, port),
    'inherited field': Derived(port, library),
    'record': (port, library),
    'values of a map': {1: library, 2: port},
    'keys of a map': {port: 1, library: 2},
    'set': {port, library},
    'two lists': [
      [port, library],
      [library, port]
    ],
    'two boxes': [Box(library), Box(port)],
    'two levels': [Box(Box(port)), Box(library)],
    'a box and the port': [Box(library), port],
    'used, port': [used, port],
    'used, box of the port': [used, Box(port)],
    'boxes of used and the port': [Box(used), Box(port)],
    'finalizer, port': [Finalizer<int>((_) {}), port],
    'closure of the port, box of the library': [hold(port), Box(library)],
    'closure of the port, two boxes of the library': [hold(port), Box(Box(library))],
    'closure of both': hold2(port, library),
    'cell of the port, two boxes of the library': [cell(port), Box(Box(library))],
    for (final MapEntry(:key, :value) in {...pairs, 'of two scopes': scopes, 'of one name': shadowed}.entries) ...{
      'port and library, $key': value(port, library),
      'library and port, $key': value(library, port),
    },
  };
  for (final MapEntry(:key, :value) in messages.entries) {
    try {
      port.sendPort.send(value);
      print('$key: sent');
    } on ArgumentError catch (e) {
      print('$key: ${named(e)}');
    }
  }
}

/// The level of the map in what [shape] makes: how many boxes of another map come first.
Future<void> levels() async {
  final shapes = <String, Object Function(Object)>{
    'box': Box.new,
    'list': (a) => [a],
    'tear-off of a method': (a) => Method(a).call,
    'of a generic method': (a) => Method(a).generic,
    'instantiated': (a) => Method(a).generic<int>,
    'of a method of an extension': (a) => Box(a).tear,
    'closure of a field': (a) => Method(a).closure(),
    'of this': (a) => Method(a).self(),
    'of this and a variable': (a) => Method(a).with_(1),
    'of a variable and this': (a) => Method(1).with_(a),
    'of a variable': hold,
    'of two variables': (a) => hold2(a, 1),
    'in a closure': twice,
    'async': later,
    'with a parameter': parameter,
    'late variable': written,
    'variable that changes': cell,
    'variable that changes and another': (a) => cellAndValue(a, 1),
    'variable and another that changes': (a) => cellAndValue(1, a),
  };
  final read = ReceivePort();
  final messages = StreamIterator(read);
  for (final MapEntry(:key, value: shape) in shapes.entries) {
    var level = 0;
    for (Object probe = keyed('probe');; probe = Box(probe), level++) {
      final message = [probe, shape(keyed('shape'))];
      armed = true;
      read.sendPort.send(message);
      await messages.moveNext();
      armed = false;
      final first = log.first;
      log.clear();
      if (first == 'shape') break;
    }
    print('$key: $level');
  }
  final list = [
    [
      keyed('first'),
      {
        Key('nested'): {Key('inner'): 3}
      }
    ],
    {
      Key('second'): [
        {Key('deep')}
      ]
    },
    [keyed('third')],
  ];
  for (final MapEntry(:key, value: pair) in pairs.entries) {
    armed = true;
    read.sendPort.send(pair(keyed('first'), keyed('second')));
    await messages.moveNext();
    armed = false;
    print('$key: $log');
    log.clear();
  }
  for (final message in [list, Pair()]) {
    armed = true;
    read.sendPort.send(message);
    await messages.moveNext();
    armed = false;
    print(log);
    log.clear();
  }
  read.close();
}

Future<void> scopesOfClosures() async {
  final read = ReceivePort();
  final messages = StreamIterator(read);
  Future<List<String>> order(Object message) async {
    armed = true;
    read.sendPort.send(message);
    await messages.moveNext();
    armed = false;
    final result = [...log];
    log.clear();
    return result;
  }

  Object deep(String name, int boxes) {
    Object result = keyed(name);
    for (var i = 0; i < boxes; i++) {
      result = Box(result);
    }
    return result;
  }

  // One more box each, to see between which of them each variable comes.
  Object beside(Object closure) => [closure, for (var i = 1; i < 6; i++) deep('$i', i)];

  String refused(Object message) {
    try {
      read.sendPort.send(message);
      return 'sent';
    } on ArgumentError catch (e) {
      return named(e);
    }
  }

  for (final MapEntry(:key, value: f) in scoped.entries) {
    Object of() => f(keyed('a'), keyed('b'));
    print('$key: ${await order(of())} ${await order(beside(of()))}');
    print('  ${[
      for (final message in [
        f(port, library),
        f(library, port),
        [f(library, 0), Box(port)],
        [f(library, 0), Box(Box(port))],
        [f(library, 0), Box(Box(Box(port)))],
        [f(0, library), Box(Box(port))],
      ])
        refused(message)
    ]}');
  }
  for (final (name, f) in [('two loops', three), ('a loop and a closure', threeMixed), ('of a list', elementDeep)]) {
    Object of() => f(keyed('a'), keyed('b'), keyed('c'));
    print('$name: ${await order(of())} ${await order(beside(of()))}');
    print('  ${[refused(f(port, library, 0)), refused(f(library, 0, port)), refused(f(0, port, library))]}');
  }
  Object four(String a, String b, String c, String d) => twoAndTwo(keyed(a), keyed(b), keyed(c), keyed(d));
  print('two and two: ${await order(four('a', 'b', 'c', 'd'))}');
  print('two closures: ${await order([four('a', 'b', 'c', 'd'), four('e', 'f', 'g', 'h')])}');
  for (final (name, f) in [('async', inAsync), ('await for', awaitFor), ('what it goes through', awaitForStream)]) {
    print('$name: ${await order(beside(await f(keyed('a'), keyed('b'))))}');
  }
  read.close();
}

/// `Isolate.exit` only checks the message, and stops at the first one.
void worker((SendPort, int) request) {
  final (answer, i) = request;
  final port = RawReceivePort();
  final library = DynamicLibrary.process();
  try {
    Isolate.exit(
        answer,
        switch (i) {
          0 => [library, port],
          1 => [port, library],
          2 => [Box(library), Box(port)],
          3 => [Box(port), library],
          4 => [hold(port), Box(library)],
          5 => [scopes(library, 0), Box(Box(port))],
          _ => [hold(port), library],
        });
  } catch (e) {
    port.close();
    answer.send('exit $i: ${named(e)}');
  }
}

// The copy of a message goes level by level: it is the order of the hash codes that the
// reading asks for, and of the objects that a message cannot hold. The refusal names the last
// one of the first object that holds any.
Future<void> main() async {
  refusals();
  port.close();
  await levels();
  await scopesOfClosures();
  for (var i = 0; i < 7; i++) {
    final answer = ReceivePort();
    await Isolate.spawn(worker, (answer.sendPort, i));
    print(await answer.first);
  }
}
