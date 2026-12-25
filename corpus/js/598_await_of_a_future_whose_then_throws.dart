// ddc-wrong: dartdevc 3.6.2 gives `then` a function that takes anything, so the ill-typed value goes on (UP51), and completes with the errors of `then` in a microtask; the VM does neither.
//
// JS116. What `then` of a `Future` written by the program throws leaves the
// function through the `await`. The function has already suspended, so its
// own future completes with the error at once, not in a later microtask: with
// nobody listening yet, the zone receives it before the caller goes on.
import 'dart:async';

class Throwing implements Future<String> {
  Future<R> then<R>(FutureOr<R> Function(String) onValue, {Function? onError}) =>
      throw 'from then';

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

/// Lets out the error of the continuation that refuses the value.
class Wrong implements Future<String> {
  Future<R> then<R>(FutureOr<R> Function(String) onValue, {Function? onError}) {
    (onValue as FutureOr<R> Function(dynamic))(10);
    print('not reached');
    return Future<R>.value();
  }

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

String kind(Object e) => e is TypeError ? 'TypeError' : '$e';

Future<void> plain(Future<String> f) async {
  await f;
  print('not reached');
}

Future<void> caught(Future<String> f) async {
  try {
    await f;
    print('not reached');
  } catch (e) {
    print('inside: ${kind(e)}');
  }
}

Future<void> again(Future<String> f) async {
  try {
    await f;
  } catch (e) {
    print('again: ${kind(e)}');
    rethrow;
  }
}

Future<void> before() async => throw 'before any await';

Future<void> main() async {
  for (final make in <Future<String> Function()>[Throwing.new, Wrong.new]) {
    await caught(make());
    for (final body in [plain, again]) {
      runZonedGuarded(() {
        body(make());
        print('after the call');
      }, (e, s) => print('zone: ${kind(e)}'));
      await Future<void>.delayed(Duration.zero);
    }
  }
  runZonedGuarded(() {
    before();
    print('after the call');
  }, (e, s) => print('zone: ${kind(e)}'));
  await Future<void>.delayed(Duration.zero);
  print('end');
}
