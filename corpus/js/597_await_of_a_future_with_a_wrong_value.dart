// ddc-wrong: dartdevc 3.6.2 gives `then` a function that takes anything, so the ill-typed value goes on (UP51); the VM refuses it.
//
// JS116. `await` on a `Future` that the program wrote: the function given to
// its `then` takes the type argument of that future. A `then` that delivers a
// value of another type, by a dynamic call or by a cast of the function, gets
// a `TypeError` there, and the code after the `await` does not run. The type
// that counts is the one of the object, not the one expected by the `await`.
import 'dart:async';

/// Calls the continuation dynamically, at once or in a microtask.
class Dynamic<T> implements Future<T> {
  final Object? value;
  final bool later;
  Dynamic(this.value, {this.later = false});

  Future<R> then<R>(FutureOr<R> Function(T) onValue, {Function? onError}) {
    void deliver() {
      try {
        (onValue as dynamic)(value);
        print('  delivered');
      } on TypeError {
        print('  refused');
      }
    }

    later ? scheduleMicrotask(deliver) : deliver();
    return Future<R>.value();
  }

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

/// Casts the continuation to one that takes anything.
class Casting<T> extends Dynamic<T> {
  Casting(super.value);

  Future<R> then<R>(FutureOr<R> Function(T) onValue, {Function? onError}) {
    print('  ${onValue is FutureOr<R> Function(Object?)}');
    print('  ${onValue is FutureOr<R> Function(int)}');
    try {
      (onValue as FutureOr<R> Function(dynamic))(value);
      print('  delivered');
    } on TypeError {
      print('  refused');
    }
    return Future<R>.value();
  }
}

/// A subclass whose type argument is not the one of the future.
class Swapped<A, B> extends Dynamic<List<B>> {
  Swapped(super.value);
}

/// `Future<int>` only through the generic superinterface.
class Ints extends Dynamic<int> {
  Ints(super.value);
}

/// The same through two classes and an interface of its own.
abstract interface class Task<T> implements Future<T> {}

class IntTask extends Swapped<String, int> implements Task<List<int>> {
  IntTask(super.value);
}

/// Hands everything to a future of the library.
class Honest<T> implements Future<T> {
  final Future<T> inner;
  Honest(this.inner);

  Future<R> then<R>(FutureOr<R> Function(T) onValue, {Function? onError}) =>
      inner.then(onValue, onError: onError);

  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<void> run(String name, Future<void> Function() body) async {
  print(name);
  unawaited(body());
  // Everything the body schedules is a microtask.
  await Future<void>.delayed(Duration.zero);
}

Future<T> generic<T>(Future<T> f) async => await f;

Future<void> main() async {
  await run('right value', () async => print('  got ${await Dynamic<String>('a')}'));
  await run('wrong value', () async {
    String s = await Dynamic<String>(1);
    print('  got $s');
  });
  await run('wrong value, later', () async {
    String s = await Dynamic<String>(1, later: true);
    print('  got $s');
  });
  await run('not caught at the await', () async {
    try {
      print('  got ${await Dynamic<String>(1)}');
    } catch (e) {
      print('  caught');
    } finally {
      print('  finally');
    }
  });
  await run('null', () async => print('  got ${await Dynamic<String>(null)}'));
  await run('nullable', () async => print('  got ${await Dynamic<String?>(null)}'));
  await run('nullable, wrong value', () async => print('  got ${await Dynamic<String?>(1)}'));
  await run('wider static type', () async {
    Future<Object?> f = Dynamic<String>(1);
    print('  got ${await f}');
  });
  await run('dynamic', () async => print('  got ${await (Dynamic<String>(1) as dynamic)}'));
  await run('unused value', () async {
    await Dynamic<String>(1);
    print('  after');
  });
  await run('a future of anything', () async {
    print('  got ${await Dynamic<dynamic>(1)}');
    print('  got ${await Dynamic<Object?>(null)}');
    await Dynamic<void>(1);
  });
  await run('FutureOr', () async {
    FutureOr<String> f = Dynamic<String>(1);
    print('  got ${await f}');
  });
  await run('generic', () async => print('  got ${await generic<String>(Dynamic<String>(1))}'));
  await run('cast', () async => print('  got ${await Casting<String>(1)}'));
  await run('cast of anything', () async => print('  got ${await Casting<Object?>(1)}'));
  await run('type argument of the supertype', () async {
    print('  got ${await Swapped<int, String>(<String>['a'])}');
    print('  got ${await Swapped<int, String>(<int>[1])}');
  });
  await run('type argument of the superinterface', () async {
    print('  got ${await Ints(1)}');
    print('  got ${await IntTask(<int>[2])}');
    unawaited((() async => print('  got ${await Ints('a')}'))());
    print('  got ${await IntTask(<String>['a'])}');
  });
  await run('async*', () async {
    Stream<String> all() async* {
      yield await Dynamic<String>('a');
      yield await Dynamic<String>(1);
    }

    // When an event is delivered against the prints of `then` is not of interest.
    final List<String> events = [];
    all().listen(events.add);
    await Future<void>.delayed(Duration.zero);
    print('  events $events');
  });
  await run('honest', () async {
    print('  got ${await Honest<String>(Future.value('a'))}');
    try {
      await Honest<String>(Future.error('b'));
    } catch (e) {
      print('  caught $e');
    }
  });
}
