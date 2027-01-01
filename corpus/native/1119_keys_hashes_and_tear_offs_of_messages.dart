// What the keys of weak objects, the identity hashes and the tear-offs are at the other end
// of a message: of an object that the isolates share, and of one that the message copies.
import 'dart:isolate';
import 'dart:typed_data';

enum E { a, b }

class K {
  const K(this.x);
  final Object? x;
}

class Two {
  const Two(this.a, this.b);
  final Object? a;
  final Object? b;
}

@pragma('vm:deeply-immutable')
final class Deep {
  Deep(this.x);
  final int x;
}

class Meth {
  void run() {}
  static void st() {}
}

class Named {
  Named(this.name);
  final String name;
  @override
  int get hashCode {
    if (names != null) names!.add(name);
    return 42;
  }
}

List<String>? names;

void top() {}
T gen<T>(T x) => x;

Object captureObject(Object o) => () => o;
Object none() => () => 1;

const table = {1: 'a', E.a: 'b'};

// A tear-off of a method of the SDK that only this isolate makes.
Object tear(dynamic receiver) => receiver.gcd;

List<Object> makeTearOff() {
  final f = tear(37);
  return [f, f.hashCode, <Object, int>{f: 7}];
}

Future<void> main() async {
  final port = ReceivePort();
  final messages = port.asBroadcastStream();
  final keys = <String, Object>{
    'plain': Object(),
    'capability': Capability(),
    'send port': port.sendPort,
    'regexp': RegExp('a+'),
    'trace': StackTrace.current,
    'int32x4': Int32x4(1, 2, 3, 4),
    'float64x2': Float64x2(1, 2),
    'closure': none(),
    'closure object': captureObject(Object()),
    'top': top,
    'static': Meth.st,
    'method': Meth().run,
    'generic': gen<int>,
    'view': Uint8List(2).asUnmodifiableView(),
    'typed': Uint8List(2),
    'const': const K(1),
    'new': K(1),
    'enum': E.a,
    'type': int,
    'list type': List<int>,
    'symbol': #a,
    'new symbol': Symbol('zz${DateTime.now().year > 1}'),
    'const list': const [1],
    'const map': const {1: 2},
    'deep': Deep(1),
    'bigint': BigInt.parse('123456789012345678901234567890'),
    'datetime': DateTime(2020),
    'duration': const Duration(seconds: 1),
    'uri': Uri.parse('http://a/b'),
  };
  for (final MapEntry(key: name, value: key) in keys.entries) {
    String held(List l) {
      final target = (l[1] as WeakReference).target;
      final way = target == null ? 'nothing' : '${identical(target, l[0])}';
      return '$way ${(l[2] as Expando)[l[0]]}';
    }

    final message = [key, WeakReference<Object>(key), Expando<int>()..[key] = 7];
    port.sendPort.send(message);
    final copy = await messages.first as List;
    print('$name: send ${held(copy)} ${identical(copy[0], key)}, run ${held(await Isolate.run(() => message))}');
  }

  // Nothing but an entry that stays behind reaches the data: the sender keeps them.
  final key = Capability();
  final data = TransferableTypedData.fromList([Uint8List(1)]);
  port.sendPort.send([key, WeakReference(key), Expando<Object>()..[key] = data]);
  await messages.first;
  print(data.materialize().lengthInBytes);

  // The values of the entries come after all that the message reaches without them.
  final a = Named('a'), b = Named('b');
  final values = Expando<Object>()
    ..[a] = {Named('value of a'): b}
    ..[b] = [
      {Named('value of b')}
    ];
  final sent = [
    values,
    {Named('first'): 1},
    a,
    [
      {Named('second')}
    ],
  ];
  names = [];
  port.sendPort.send(sent);
  await messages.first;
  print(names);
  names = null;
  port.close();

  // The hash and the tables of a tear-off that this isolate did not make.
  final message = await Isolate.run(makeTearOff);
  final f = message[0], map = message[2] as Map;
  final before = f.hashCode, found = map[f], own = tear(37);
  print([before == message[1], found, f == own, before == f.hashCode, map[f]]);

  // The same constant has the same hash in two isolates, and its moved tables stay right.
  print(identityHashCode(E.a) == await Isolate.run(() => identityHashCode(E.a)));
  print(identityHashCode(const K(E.a)) == await Isolate.run(() => identityHashCode(const K(E.a))));
  print(await Isolate.run(() {
        final text = table[E.a];
        return '$text ${identityHashCode(table)}';
      }) ==
      'b ${identityHashCode(table)}');
  final byIdentity = await Isolate.run(() => Map<Object, int>.identity()
    ..[E.b] = 1
    ..[const K(E.a)] = 2);
  print('${byIdentity[E.b]} ${byIdentity[const K(E.a)]}');
  final expando = await Isolate.run(() => Expando<int>()
    ..[E.a] = 42
    ..[const K(E.b)] = 43);
  print('${expando[E.a]} ${expando[const K(E.b)]}');
  const zeros = [Two(null, 0), Two(0, null), Two(false, 0.0), Two(0.0, false), Two(-9223372036854775808, 1), Two(-0.0, 1)];
  print(zeros.map(identityHashCode).toSet().length);
}
