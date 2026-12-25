// Every kind of wait, which the runtime of the SDK answers in code of its own.
import 'dart:async';

class Later implements Future<int> {
  @override
  Future<R> then<R>(FutureOr<R> Function(int) next, {Function? onError}) =>
      Future.value(3).then(next, onError: onError);

  @override
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<int> one() async => 1;

Stream<int> two() async* {
  yield await one() + 1;
  yield* Stream.value(5);
}

Iterable<int> four(int n) sync* {
  while (n-- > 0) yield n;
}

void main() async {
  print(await one());
  await for (final x in two()) print(x);
  print(await Later());
  FutureOr<int> now = 4;
  print(await now);
  print(four(4).toList());
  try {
    await Future<int>.error('gone');
  } catch (e) {
    print(e);
  }
}
