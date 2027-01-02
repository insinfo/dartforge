// An isolate inside a recursion without loops answers an immediate `ping` and stops on
// an immediate `kill`: every function that calls another serves the requests at its
// entry, with its arguments intact (N281).
import 'dart:async';
import 'dart:ffi';
import 'dart:isolate';

final _allocate = DynamicLibrary.process().lookupFunction<
    Pointer<Int32> Function(IntPtr), Pointer<Int32> Function(int)>('malloc');

/// The time is also over when the main isolate has the answer, which it writes in the
/// memory that the two share: the recursion ends soon if it answers, and after 700 ms if
/// it does not.
class Limit extends Stopwatch {
  Limit(this.answered);
  final Pointer<Int32> answered;
  @override
  int get elapsedMilliseconds =>
      answered.value != 0 ? 700 : super.elapsedMilliseconds;
}

/// Calls itself until the time is over.
void tree(Stopwatch watch, int depth) {
  if (depth == 0 || watch.elapsedMilliseconds >= 700) return;
  tree(watch, depth - 1);
  tree(watch, depth - 1);
}

class Left {
  final Right other = Right();
  void go(Stopwatch watch, int depth) {
    if (depth == 0 || watch.elapsedMilliseconds >= 700) return;
    other.go(this, watch, depth - 1);
    other.go(this, watch, depth - 1);
  }
}

class Right {
  void go(Left other, Stopwatch watch, int depth) => other.go(watch, depth);
}

/// The arguments reach the body as they were given: eight places, of all kinds.
int mixed(
  Stopwatch watch,
  int depth,
  double half,
  String name,
  List<int> list,
  double third,
  int? none,
  Object other,
) {
  if (depth == 0 || watch.elapsedMilliseconds >= 700) return 0;
  final wrong = half != depth / 2 ||
      name != '$depth' ||
      list.single != depth ||
      third != depth / 3 ||
      none != null ||
      other is! Stopwatch;
  final next = depth - 1;
  return (wrong ? 1 : 0) +
      mixed(watch, next, next / 2, '$next', [next], next / 3, none, other) +
      mixed(watch, next, next / 2, '$next', [next], next / 3, none, other);
}

/// A tree built by the constructor itself.
class Node {
  final Node? left, right;
  Node(Stopwatch watch, int depth)
      : left = grow(watch, depth),
        right = grow(watch, depth);
  static Node? grow(Stopwatch watch, int depth) =>
      depth == 0 || watch.elapsedMilliseconds >= 700
          ? null
          : Node(watch, depth - 1);
}

late final Stopwatch clock;
final int initializedLate = () {
  tree(clock, 60);
  return 0;
}();

int endless(int n) => endless(n + 1) + 1;

/// Finds the end of the stack again and again.
int overflows(Stopwatch watch, int depth) {
  if (depth == 0 || watch.elapsedMilliseconds >= 700) return 0;
  var wrong = 0;
  try {
    wrong += endless(0);
  } on StackOverflowError {
    // The expected error.
  }
  return wrong + overflows(watch, depth - 1) + overflows(watch, depth - 1);
}

Object run(String name, Stopwatch watch) {
  switch (name) {
    case 'tree':
      tree(watch, 60);
    case 'two classes':
      Left().go(watch, 60);
    case 'closure':
      late final void Function(int) call;
      call = (depth) {
        if (depth == 0 || watch.elapsedMilliseconds >= 700) return;
        call(depth - 1);
        call(depth - 1);
      };
      call(60);
    case 'constructor':
      Node(watch, 60);
    case 'initializer':
      clock = watch;
      return initializedLate;
    case 'finally':
      try {
        throw StateError('before');
      } catch (_) {
        tree(watch, 2);
      } finally {
        tree(watch, 60);
      }
    case 'arguments':
      return mixed(watch, 60, 30.0, '60', [60], 20.0, null, watch);
    case 'end of the stack':
      return overflows(watch, 60);
  }
  return 0;
}

void work((SendPort, String, int) message) {
  final (out, name, answered) = message;
  final watch = Limit(Pointer.fromAddress(answered))..start();
  out.send('busy');
  try {
    out.send(run(name, watch));
  } finally {
    out.send('finally');
  }
}

/// What the isolate sends while `requests` reach it inside the recursion.
Future<void> check(
    String name, void Function(Isolate, SendPort) requests) async {
  final port = ReceivePort();
  final answered = _allocate(4)..value = 0;
  final isolate = await Isolate.spawn(
    work,
    (port.sendPort, name, answered.address),
    onExit: port.sendPort,
  );
  final seen = <Object?>[];
  await for (final message in port) {
    seen.add(message);
    if (message == 'busy') requests(isolate, port.sendPort);
    if (message == 'ping') answered.value = 1;
    if (message == null) break;
  }
  print('$name: $seen');
}

Future<void> main() async {
  const immediate = Isolate.immediate;
  void kill(Isolate isolate, SendPort port) =>
      isolate.kill(priority: immediate);
  void ping(Isolate isolate, SendPort port) =>
      isolate.ping(port, response: 'ping', priority: immediate);
  void pings(Isolate isolate, SendPort port) {
    final silent = ReceivePort();
    for (var i = 0; i < 1000; i++) {
      isolate.ping(silent.sendPort, priority: immediate);
    }
    silent.close();
    ping(isolate, port);
  }

  const names = [
    'tree',
    'two classes',
    'closure',
    'constructor',
    'initializer',
    'finally',
  ];
  for (final name in names) {
    await check(name, ping);
    await check(name, kill);
  }
  await check('arguments', pings);
  await check('end of the stack', pings);
  await check('end of the stack', kill);
}
