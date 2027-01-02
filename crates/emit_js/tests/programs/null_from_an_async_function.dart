// A `null` that the function cannot give, from a value of type `dynamic`: the error goes
// to the future, and the program goes on. A `return` inside a `try` with a `catch` has
// another result in dart2js -O3, which does not check the value there, and is not here.
import 'dart:async';

dynamic none() => null;

Future<int> atOnce() async => none();

Future<int> afterAwait() async {
  await null;
  return none();
}

Future<int> withFinally() async {
  try {
    await null;
    return none();
  } finally {
    print('finally');
  }
}

Future<int> awaitInFinally() async {
  try {
    await null;
    return none();
  } finally {
    await null;
    print('finally');
  }
}

Future<int> inCatch() async {
  try {
    await null;
    throw 1;
  } catch (e) {
    return none();
  }
}

Future<int> inLoop() async {
  for (var i = 0; i < 3; i++) {
    await null;
    if (i == 1) return none();
  }
  return 0;
}

Future<T> generic<T>() async {
  await null;
  return none();
}

FutureOr<int> futureOr() async {
  await null;
  return none();
}

Future<int?> nullable() async {
  await null;
  return none();
}

Future<void> nothing() async {
  await null;
  return none();
}

Future<void> run(String name, Function body) async {
  try {
    print('$name ${await body()}');
  } catch (e) {
    print('$name error ${e is TypeError}');
  }
}

Future<void> main() async {
  await run('at once', atOnce);
  await run('after await', afterAwait);
  await run('finally', withFinally);
  await run('await in finally', awaitInFinally);
  await run('catch', inCatch);
  await run('loop', inLoop);
  await run('int', generic<int>);
  await run('int?', generic<int?>);
  await run('FutureOr', futureOr);
  await run('nullable', nullable);
  await run('void', nothing);
  print(await atOnce().then((v) => 'value', onError: (Object e) => 'onError'));
  await runZonedGuarded(() async {
    afterAwait();
    await Future<void>.delayed(const Duration(milliseconds: 5));
  }, (e, _) => print('zone ${e is TypeError}'));
  print('end');
}
