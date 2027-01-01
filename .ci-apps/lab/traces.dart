import 'dart:async';

void main() {
  Timer.run(() => throw 'plain');
  Future<void>.error(StateError('no trace'), StackTrace.empty);
  Future<void>.error(StateError('a trace'), StackTrace.fromString('the trace'));
  Completer<void>().completeError('completer', StackTrace.fromString('two\nlines'));
  Timer.run(() => Error.throwWithStackTrace('thrown', StackTrace.fromString('of the throw')));
  Timer.run(() {
    try {
      Error.throwWithStackTrace('caught', StackTrace.fromString('the same'));
    } catch (e, s) {
      print('$e: $s');
    }
  });
  Timer.run(() {
    try {
      throw StateError('again');
    } catch (e, s) {
      print(s.toString().isNotEmpty);
      Error.throwWithStackTrace(ArgumentError('another object'), s);
    }
  });
  () async {
    try {
      await Future<void>.error('in a body', StackTrace.fromString('of the future'));
    } catch (e, s) {
      print('$e: $s');
      rethrow;
    }
  }();
}
