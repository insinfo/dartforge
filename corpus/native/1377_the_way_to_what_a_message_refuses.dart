// vm-wrong: the VM 3.6.2 names no field or another one in an object with type arguments or with fields of a superclass; 3.14.5 is right (UP245)
// sdk-3.14: vm-right
// The refusal of a message tells the way from the object to the message, as the VM: the field
// of each object, the variable of each closure and its function (N272).
import 'dart:async';
import 'dart:collection';
import 'dart:isolate';
import 'dart:typed_data';

class Box<T> {
  Box(this.x);
  T x;
  void method([int a = 0]) => x.hashCode;
  void Function() get getter => () => print('$T $x');
  void entry(Object? message) {}
}

class Two {
  Two(this._hidden, this.other, [this.number = 1]);
  final Object? _hidden;
  final int number;
  Object? other;
}

class Below extends Two {
  Below(super._hidden, super.other, this.mine);
  Object? mine;
}

mixin Mixed {
  Object? mixed;
  void Function() inMixin(Object o) => () => o.hashCode;
}

class WithMixin extends Box<int> with Mixed {
  WithMixin() : super(3);
}

class Maker {
  Maker(Object o) : made = (() => o.hashCode);
  Maker.named(Object o) : made = (() => 1 + o.hashCode);
  factory Maker.factory(Object o) => Maker(1)..made = () => 2 + o.hashCode;
  void Function() made;
  set maker(Object o) => made = () => 3 + o.hashCode;
  void Function() operator +(Object o) => () => 4 + o.hashCode;
  void Function() operator [](Object o) => () => 5 + o.hashCode;
  static void Function() fixed(Object o) => () => 6 + o.hashCode;
}

extension Extended on Box<Object> {
  void extended() => x.hashCode;
  void Function() get closure => () => 7 + x.hashCode;
}

extension type Wrapped(Object o) {
  void Function() get closure => () => 8 + o.hashCode;
}

enum Kind {
  one;

  void Function() of(Object o) => () => 9 + o.hashCode;
}

void Function() hold(Object a) => () => a.hashCode;

void Function() named(Object a) {
  void inner() => a.hashCode;
  return inner;
}

void Function() deep(Object a) {
  var n = 1;
  return () {
    n++;
    (() => a.hashCode + n)();
  };
}

void Function() scopes(Object a) {
  final outer = [1];
  {
    final inner = Box<Object>(a);
    return () {
      outer.add(1);
      inner.hashCode;
    };
  }
}

void Function() twoRoads(Object bad) {
  final first = Box<Object>(bad), second = [bad];
  return () => (first, second);
}

void Function() late1(Object a) {
  late final Object z;
  z = a;
  return () => z.hashCode;
}

T Function(T) generic<T>(Object o) {
  T f(T x) {
    o.hashCode;
    return x;
  }

  return f;
}

final top = (Object a) => () => a.hashCode;

late RawReceivePort bad;

final cases = <String, Object? Function()>{
  'itself': () => bad,
  'list': () => [1, bad],
  'fixed list': () => List<Object>.filled(3, bad),
  'unmodifiable list': () => List<Object>.unmodifiable([1, bad]),
  'lists': () => [
        1,
        [bad],
        2
      ],
  'map': () => {'a': bad},
  'set': () => {bad},
  'box': () => Box(bad),
  'hidden': () => Two(bad, 1),
  'other': () => Two(1, bad),
  'both': () => Two(bad, bad),
  'two ways': () => Two([bad], Box<Object>(bad)),
  'below': () => Below(1, 2, bad),
  'above': () => Below(1, bad, 2),
  'of a mixin': () => WithMixin()..mixed = bad,
  'record': () => (1, bad),
  'record in a box': () => Box((1, a: bad)),
  'closure': () => hold(bad),
  'named closure': () => named(bad),
  'deep closure': () => deep(bad),
  'scopes': () => scopes(bad),
  'two roads': () => twoRoads(bad),
  'late variable': () => late1(bad),
  'generic closure': () => generic<int>(bad),
  'top variable': () => top(bad),
  'method': () => Box<Object>(bad).method,
  'getter': () => Box<Object>(bad).getter,
  'constructor': () => Maker(bad).made,
  'named constructor': () => Maker.named(bad).made,
  'factory': () => Maker.factory(bad).made,
  'setter': () => (Maker(1)..maker = bad).made,
  'operator': () => Maker(1) + bad,
  'index': () => Maker(1)[bad],
  'static method': () => Maker.fixed(bad),
  'mixin': () => WithMixin().inMixin(bad),
  'extension method': () => Box<Object>(bad).extended,
  'extension getter': () => Box<Object>(bad).closure,
  'extension type': () => Wrapped(bad).closure,
  'enum': () => Kind.one.of(bad),
  'closure of a closure': () => hold(hold(bad)),
  'closure in a box': () => Box(hold([bad])),
  'queue': () => Queue<Object>.of([bad]),
  'tree': () => SplayTreeMap<int, Object>()..[1] = bad,
  'view': () => UnmodifiableListView<Object>([bad]),
  'error': () => ArgumentError.value(bad, 'n', 'm'),
  'completer': () => Box<Object>([Completer<int>()]),
  'cycle': () {
    final a = <Object>[];
    a.add(a);
    a.add(Two(a, [bad]));
    return a;
  },
  'used': () => [TransferableTypedData.fromList([Uint8List(1)])..materialize()],
};

/// Without the folder of the program and the number of a private name.
String clean(Object e) =>
    '$e'.replaceAll(RegExp(r'file:[^ )]*/'), 'file:///').replaceAll(RegExp(r'@\d+'), '').trim();

void leave((SendPort, String) message) {
  final (port, name) = message;
  bad = RawReceivePort()..close();
  try {
    Isolate.exit(port, cases[name]!());
  } catch (e) {
    Isolate.exit(port, clean(e));
  }
}

class Plain {
  const Plain();
}

void nothing(Object? message) {}

Future<void> main() async {
  bad = RawReceivePort()..close();
  final port = RawReceivePort()..close();
  for (final MapEntry(:key, :value) in cases.entries) {
    try {
      port.sendPort.send(value());
      print('$key: sent');
    } catch (e) {
      print('$key: ${clean(e)}');
    }
  }
  // `Isolate.exit` has the way before the reason.
  for (final name in ['itself', 'lists', 'map', 'both', 'above', 'record in a box', 'tree']) {
    final result = ReceivePort();
    await Isolate.spawn(leave, (result.sendPort, name));
    print('exit $name: ${await result.first}');
  }
  for (final (name, run) in <(String, Future<Object?> Function())>[
    ('spawn, message', () => Isolate.spawn(nothing, [bad])),
    ('spawn, method', () => Isolate.spawn(Box<Object>(bad).entry, 1)),
    ('run, closure', () => Isolate.run(() => bad.hashCode + port.hashCode)),
    ('run, variable', () {
      final held = bad;
      return Isolate.run(() => held.hashCode);
    }),
    ('run, result', () => Isolate.run(() => Two(1, RawReceivePort()..close()))),
    ('run, error', () => Isolate.run(() => throw Two(RawReceivePort()..close(), 1))),
  ]) {
    try {
      await run();
      print('$name: done');
    } catch (e) {
      print('$name: ${e.runtimeType} ${clean(e)}');
    }
  }
  // A message that is serialized.
  for (final message in [
    Two(1, 2),
    List<Object>.filled(1, Two(1, 2)),
    const [Plain()],
  ]) {
    try {
      Isolate.current.ping(port.sendPort, response: message);
      print('ping: sent');
    } catch (e) {
      print('ping: ${clean(e)}');
    }
  }
}
