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

/// The inner future takes the function only if its type allows it.
class Box<T> implements Future<T> {
  final dynamic inner;
  Box(this.inner);

  Future<R> then<R>(FutureOr<R> Function(T) onValue, {Function? onError}) =>
      inner.then<R>(onValue, onError: onError);

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

/// The function is refused at the entry of `then`.
class Wide implements Future<int> {
  Future<R> then<R>(covariant FutureOr<R> Function(Object?) onValue,
      {Function? onError}) {
    print('  entered');
    return Future<int>.value(1).then<R>(onValue);
  }

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<void> attempt(String name, Future<Object?> f) async {
  print(name);
  try {
    print('  got ${await f}');
  } on TypeError {
    print('  refused');
  }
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
  await attempt('box, the same type', Box<int>(Future<int>.value(1)));
  await attempt('box, another type', Box<int>(Future<dynamic>.value(1)));
  await attempt('box, dynamic', Box<dynamic>(Future<dynamic>.value(1)));
  await attempt('wider parameter', Wide());
  final boxes = <Future<Object?>>[
    for (var i = 0; i < 3; i++) ...[
      Box<int>(Future<int>.value(i)),
      Box<String>(Future<String>.value('$i')),
    ],
  ];
  for (final f in boxes) {
    print('in turns ${await f}');
  }
  print('async*');
  stream(Probe<int>(3)).listen((x) => print('  event $x'));
  await Future<void>.delayed(Duration.zero);
}
