// diverge-ddc: `package:js` only exists on the web; on the VM the program does not compile.
// JavaScript gives `null` where the declaration says `int`, and an `async` function of
// type `Future<int>` returns it: the error goes to the future, and the program goes on.
@JS()
library members;

import 'dart:async';

import 'package:js/js.dart';

@JS()
@anonymous
class Options {
  external factory Options();
  external int get missing;
}

Future<int> atOnce() async => Options().missing;

Future<int> afterAwait() async {
  await null;
  return Options().missing;
}

Future<int> withFinally() async {
  try {
    await null;
    return Options().missing;
  } finally {
    print('finally');
  }
}

Future<int?> nullable() async {
  await null;
  return Options().missing;
}

Future<void> run(String name, Future<Object?> Function() body) async {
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
  await run('nullable', nullable);
  print(await atOnce().then((v) => 'value', onError: (Object e) => 'onError'));
  print('end');
}
