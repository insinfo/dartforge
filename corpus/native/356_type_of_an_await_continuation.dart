// `await` of a `Future<T>` that the program wrote: the function given to its
// `then` is a function of the `T` of the object, and refuses another value.
import 'dart:async';

class Probe<T> implements Future<T> {
  final Object? value;
  Probe(this.value);

  Future<R> then<R>(FutureOr<R> Function(T) onValue, {Function? onError}) {
    final Object f = onValue;
    print('${f is Function(Object?)} ${f is Function(num)} ${f is Function(int)} '
        '${f is Function(String)} ${f is Function(Never)} ${f is Function()}');
    try {
      (onValue as dynamic)(value);
      print('  delivered');
    } on TypeError catch (e) {
      print('  $e');
    }
    return Future<R>.value();
  }

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

class Ints extends Probe<int> {
  Ints(super.value);
}

class Lists<A> extends Probe<List<A>> {
  Lists(super.value);
}

Future<void> show(String name, Future<Object?> f) async {
  print(name);
  () async {
    print('  got ${await f}');
  }();
  await Future<void>.delayed(Duration.zero);
}

Stream<Object?> stream(Future<Object?> f) async* {
  yield await f;
}

void main() async {
  await show('int', Probe<int>(1));
  await show('num', Probe<num>(1.5));
  await show('Object?', Probe<Object?>(null));
  await show('dynamic', Probe<dynamic>('a'));
  await show('subclass', Ints(2));
  await show('subclass, wrong value', Ints('a'));
  await show('generic subclass', Lists<int>(<int>[1]));
  await show('generic subclass, wrong value', Lists<int>(<num>[1]));
  print('async*');
  stream(Probe<int>(3)).listen((x) => print('  event $x'));
  await Future<void>.delayed(Duration.zero);
}
