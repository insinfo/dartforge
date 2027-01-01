// An asynchronous error writes the stack trace in the `Error` that has none yet,
// and only in the field that comes from `Error` by inheritance.
import 'dart:async';

class BaseError extends Error {
  Object? marker;
}

class ChildError extends BaseError {
  StackTrace? _stackTrace;
}

class InterfaceOnly implements Error {
  Object? marker;
  StackTrace? stackTrace;
}

class Plain {
  Object? marker;
}

Future<void> main() async {
  final first = StackTrace.fromString('first');
  final second = StackTrace.fromString('second');
  final sdk = StateError('bad state');
  Future<void>.error(sdk, first).ignore();
  print('future ${identical(sdk.stackTrace, first)}');
  final child = ChildError();
  final c = Completer<void>();
  c.future.ignore();
  c.completeError(child, first);
  print('complete ${child.stackTrace} ${child.marker} ${child._stackTrace}');
  final sync = Completer<void>.sync();
  sync.future.ignore();
  sync.completeError(child, second);
  print('complete again ${child.stackTrace}');
  final streamError = ArgumentError('bad');
  final stream = StreamController<int>();
  stream.stream.listen(null, onError: (Object e, StackTrace s) {
    print('listen ${(e as Error).stackTrace} $s');
  });
  stream.addError(streamError, first);
  print('add ${streamError.stackTrace}');
  await stream.close();
  try {
    throw child;
  } catch (e, s) {
    print('throw later ${child.stackTrace} ${identical(s, first)}');
  }
  try {
    Error.throwWithStackTrace(child, second);
  } catch (e, s) {
    print('explicit later ${child.stackTrace} $s');
  }
  final thrown = ChildError();
  try {
    Error.throwWithStackTrace(thrown, first);
  } catch (_) {}
  try {
    await Future<void>.error(thrown, second);
  } catch (e, s) {
    print('throw first ${thrown.stackTrace} $s');
  }
  final empty = ChildError();
  Future<void>.error(empty).ignore();
  print('default ${identical(empty.stackTrace, StackTrace.empty)}');
  final fake = InterfaceOnly();
  Future<void>.error(fake, first).ignore();
  try {
    throw fake;
  } catch (_) {}
  print('implements ${fake.marker} ${fake.stackTrace}');
  final plain = Plain();
  Future<void>.error(plain, first).ignore();
  print('plain ${plain.marker}');
  final replacement = ChildError();
  final original = ChildError();
  runZoned(() {
    Future<void>.error(original, first).ignore();
  }, zoneSpecification: ZoneSpecification(
    errorCallback: (self, parent, zone, error, stack) =>
        AsyncError(replacement, second),
  ));
  print('zone ${original.stackTrace} ${replacement.stackTrace}');
}
