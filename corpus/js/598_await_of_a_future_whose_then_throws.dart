// ddc-wrong: dartdevc 3.6.2 completes with the errors of `then` in a microtask; the VM does not.
//
// JS116. What `then` of a `Future` written by the program throws leaves the
// function through the `await`. The function has already suspended, so its
// own future completes with the error at once, not in a later microtask: with
// nobody listening yet, the zone receives it before the caller goes on.
import 'dart:async';

class Throwing implements Future<String> {
  Future<R> then<R>(FutureOr<R> Function(String) onValue,
          {Function? onError}) =>
      throw 'from then';

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<void> plain(Future<String> f) async {
  await f;
  print('not reached');
}

Future<void> caught(Future<String> f) async {
  try {
    await f;
    print('not reached');
  } catch (e) {
    print('inside: $e');
  }
}

Future<void> again(Future<String> f) async {
  try {
    await f;
  } catch (e) {
    print('again: $e');
    rethrow;
  }
}

Future<void> replaced(Future<String> f) async {
  try {
    await f;
  } catch (e) {
    throw 'instead of: $e';
  }
}

Future<int> swallowed(Future<String> f) async {
  try {
    await f;
  } catch (e) {
    print('swallowed: $e');
  }
  return 1;
}

Future<void> before() async => throw 'before any await';

Future<void> main() async {
  await caught(Throwing());
  for (final body in [plain, again, replaced]) {
    runZonedGuarded(() {
      body(Throwing());
      print('after the call');
    }, (e, s) => print('zone: $e'));
    await Future<void>.delayed(Duration.zero);
  }
  final result = swallowed(Throwing());
  scheduleMicrotask(() => print('a microtask of before'));
  result.then((v) => print('value: $v'));
  await Future<void>.delayed(Duration.zero);
  runZonedGuarded(() {
    before();
    print('after the call');
  }, (e, s) => print('zone: $e'));
  await Future<void>.delayed(Duration.zero);
  print('end');
}
