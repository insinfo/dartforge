// What `ping` and `addOnExitListener` take as a response. A control message leaves the
// isolate group, and only numbers, strings, lists, maps, sets, typed data, ports and the
// types of those do. No `hashCode` of the program runs where the message arrives.
import 'dart:async';
import 'dart:collection';
import 'dart:ffi' show Pointer, nullptr;
import 'dart:isolate';
import 'dart:typed_data';

enum E { a }

class K {
  const K(this.x);
  final int x;
  @override
  int get hashCode => throw 'asked';
  @override
  String toString() => 'K';
}

class Box<T> {}

class Answers {
  Answers(ReceivePort port) {
    port.listen((answer) => _next.complete(answer));
  }

  Completer<Object?> _next = Completer();

  Future<Object?> get next {
    _next = Completer();
    return _next.future;
  }
}

void top() {}

// Without the way to the object, which each version writes in another form.
String reason(Object e) => '$e'.split(RegExp('\n| <- ')).first.replaceFirst(RegExp('via .*'), 'via');

Future<void> main() async {
  final ports = ReceivePort();
  final answers = Answers(ports);
  final transferred = TransferableTypedData.fromList([Uint8List(1)])..materialize();
  final responses = <String, Object?>{
    'null': null,
    'int': 1,
    'mint': 1 << 62,
    'double': 1.5,
    'bool': true,
    'string': 'a',
    'string 2': 'a\u0100',
    'list': [1, 'a', null],
    'fixed': List<int>.filled(2, 7),
    'const list': const [1, 2],
    'map': {1: 'a', 'b': 2},
    'const map': const {1: 'a'},
    'set': {1, 'a'},
    'const set': const {1},
    'deep': [
      {
        'a': [
          {1}
        ]
      }
    ],
    'typed': Uint8List.fromList([1, 2]),
    'view': Uint8List.sublistView(Uint8List.fromList([1, 2, 3]), 1),
    'byte data': ByteData(2),
    'send port': ports.sendPort,
    'capability': Isolate.current.pauseCapability,
    'type int': int,
    'type list': List<Map<String, int?>>,
    'type object': Object,
    'type dynamic': dynamic,
    'type void': Future<void>,
    'type K': K,
    'type of K': <K>[],
    'type K?': <K?>[],
    'type function': <void Function()>[],
    'type record': <(int, int)>{},
    'type iterable': <Iterable<int>>[],
    'type duration': <String, Duration>{},
    'function type': top.runtimeType,
    'K': K(1),
    'const K': const K(1),
    'K in a set': Set<K>.identity()..add(K(1)),
    'K in a map': {'a': K(1)},
    'K in a list': [1, K(1), 2],
    'enum': E.a,
    'generic': Box<int>(),
    'object': Object(),
    'symbol': #a,
    'datetime': DateTime(2020),
    'duration': Duration.zero,
    'bigint': BigInt.two,
    'uri': Uri.parse('a'),
    'error': ArgumentError('a'),
    'closure': () => 1,
    'top': top,
    'record': (1, 2),
    'named record': (a: 1),
    'record with both': [(1, a: 2)],
    'regexp': RegExp('a'),
    'trace': StackTrace.current,
    'hash map': HashMap<int, int>(),
    'queue': ListQueue<int>(),
    'splay': SplayTreeMap<int, int>(),
    'unmodifiable': List<int>.unmodifiable([1]),
    'unmodifiable view': UnmodifiableListView([1]),
    'weak': WeakReference(Object()),
    'expando': Expando<int>(),
    'receive port': ports,
    'raw port': RawReceivePort(null)..close(),
    'pointer': nullptr,
    'transferred': transferred,
    'finalizer': Finalizer<int>((_) {}),
    'future': Future<void>.value(),
    'buffer': StringBuffer('a'),
  };
  for (final MapEntry(key: name, value: response) in responses.entries) {
    var result = 'sent';
    try {
      Isolate.current.ping(ports.sendPort, response: response);
      final answer = await answers.next.timeout(const Duration(seconds: 1), onTimeout: () => 'lost');
      result = '$answer ${identical(answer, response)} ${answer.runtimeType}';
    } catch (e) {
      result = '${e.runtimeType} ${reason(e)}';
    }
    print('$name: $result');
    try {
      Isolate.current
        ..addOnExitListener(ports.sendPort, response: response)
        ..removeOnExitListener(ports.sendPort);
    } catch (e) {
      if (!result.endsWith(reason(e))) print('  exit listener: ${reason(e)}');
    }
  }
  ports.close();
}
