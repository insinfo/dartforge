// ddc-wrong: dartdevc 3.6.2 gives `then` a function that takes anything, so the ill-typed value goes on (UP51), and completes with the errors of `then` in a microtask; the VM does neither.
//
// JS116. `then` of a `Future` written by the program casts the continuation of the
// `await` to a function that takes anything and lets out the error of the cast: the
// function completes with it at once.
import 'dart:async';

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

Future<void> main() async {
  await caught(Wrong());
  for (final body in [plain, again]) {
    runZonedGuarded(() {
      body(Wrong());
      print('after the call');
    }, (e, s) => print('zone: ${kind(e)}'));
    await Future<void>.delayed(Duration.zero);
  }
  print('end');
}
