// JS116. The error that `then` of a `Future` written by the program throws is an
// object like any other: thrown again by another `async` function that has not
// suspended, it completes the future of that one in a microtask.
import 'dart:async';

class Throwing implements Future<int> {
  final Object error;
  Throwing(this.error);

  Future<R> then<R>(FutureOr<R> Function(int) onValue, {Function? onError}) {
    if (error == 'of JavaScript') {
      // On the web, an error of the JavaScript engine.
      dynamic nothing;
      nothing.missing();
    }
    throw error;
  }

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

late Object kept;
late StackTrace trace;

Future<void> again() async => throw kept;
Future<void> withItsTrace() async => Error.throwWithStackTrace(kept, trace);

Future<void> keep(Object error) async {
  try {
    await Throwing(error);
  } catch (e, s) {
    kept = e;
    trace = s;
  }
}

Future<void> inside(Object error) async {
  try {
    await Throwing(error);
  } catch (e, s) {
    kept = e;
    trace = s;
    watch('inside, again', again);
    watch('inside, with its trace', withItsTrace);
  }
}

String kind(Object e) => switch (e) {
      String() => e,
      NoSuchMethodError() => 'NoSuchMethodError',
      _ => 'another error',
    };

void watch(String name, Future<void> Function() body) {
  runZonedGuarded(() {
    body();
    print('$name: after the call');
  }, (e, s) => print('$name: zone: ${kind(e)}'));
}

Future<void> main() async {
  for (final error in ['text', StateError('state'), 'of JavaScript']) {
    await keep(error);
    watch('again', again);
    watch('with its trace', withItsTrace);
    await Future<void>.delayed(Duration.zero);
    await inside(error);
    await Future<void>.delayed(Duration.zero);
  }
}
