import 'dart:isolate';

class StateError {
  StateError(this.message);
  final Object? message;

  @override
  String toString() => throw 'inner';
}

class FormatException implements Exception {
  final message = 'mine', source = 'text', offset = 2;

  @override
  String toString() => throw 'inner';
}

class _StackTrace implements StackTrace {
  @override
  String toString() => throw 'inner';
}

class Pair<T> {
  @override
  String toString() => throw 'inner';
}

void _dartforgeDescribeError(Object error, Object trace) => print('not here');

void throws(int n) {
  Error.throwWithStackTrace([StateError('mine'), FormatException(), Pair<int>()][n], _StackTrace());
}

// An error whose text fails is told by its class, as the program declares it.
Future<void> main() async {
  _dartforgeDescribeError;
  for (var n = 0; n < 3; n++) {
    final port = ReceivePort();
    await Isolate.spawn(throws, n, onError: port.sendPort);
    print(await port.first);
  }
  throw StateError('mine');
}
