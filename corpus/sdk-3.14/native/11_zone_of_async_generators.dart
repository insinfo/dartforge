// The body of an `async*` function runs in the zone of the subscription, also
// after a `resume` or an event of another zone. Until 3.13 a body that resumed
// after a `yield` ran in the zone of the one that resumed it.
import 'dart:async';

final log = <String>[];

String get zone => '${Zone.current[#name] ?? 'root'}';

Stream<int> generator(int n, [Stream<int>? inner]) async* {
  log.add('start in $zone');
  try {
    for (var i = 0; i < n; i++) {
      yield i;
      log.add('after yield $i in $zone');
      await null;
      log.add('after await $i in $zone');
    }
    if (inner != null) {
      yield* inner;
      log.add('after yield* in $zone');
    }
  } finally {
    log.add('finally in $zone');
  }
}

R inZone<R>(String name, R Function() body) =>
    runZoned(body, zoneValues: {#name: name});

/// A zone that says what is registered and scheduled in it.
R traced<R>(String name, R Function() body) => runZoned(body,
    zoneValues: {#name: name},
    zoneSpecification: ZoneSpecification(
      scheduleMicrotask: (self, parent, zone, f) {
        log.add('$name schedules');
        parent.scheduleMicrotask(zone, f);
      },
    ));

Future<void> turns([int n = 30]) async {
  for (var i = 0; i < n; i++) {
    await null;
  }
}

Future<void> section(String title, Future<void> Function() body) async {
  log.clear();
  await body();
  print('== $title');
  log.forEach(print);
}

Future<void> main() async {
  await section('created in one zone, listened in another', () async {
    final stream = inZone('creator', () => generator(2));
    inZone('listener', () {
      stream.listen((e) => log.add('got $e in $zone'),
          onDone: () => log.add('done in $zone'));
    });
    await turns();
  });

  await section('resumed in another zone', () async {
    late StreamSubscription<int> sub;
    inZone('listener', () {
      sub = generator(3).listen((e) => log.add('got $e in $zone'));
    });
    await turns(2);
    inZone('pauser', () => sub.pause());
    await turns();
    log.add('resume');
    inZone('resumer', () => sub.resume());
    await turns();
  });

  await section('cancelled in another zone', () async {
    late StreamSubscription<int> sub;
    inZone('listener', () {
      sub = generator(3).listen((e) {
        log.add('got $e in $zone');
        sub.pause();
      });
    });
    await turns();
    await inZone('canceller', () => sub.cancel());
    log.add('cancelled');
  });

  await section('yield* of a stream of another zone', () async {
    final inner = StreamController<int>();
    final stream = inZone('creator', () => generator(1, inner.stream));
    inZone('listener', () {
      stream.listen((e) => log.add('got $e in $zone'),
          onDone: () => log.add('done in $zone'));
    });
    await turns();
    inZone('adder', () {
      inner.add(7);
      inner.close();
    });
    await turns();
  });

  await section('the zone schedules the body', () async {
    final stream = traced('creator', () => generator(1));
    traced('listener', () {
      stream.listen((e) => log.add('got $e in $zone'));
    });
    await turns();
  });

  await section('an error of the body', () async {
    final done = Completer<void>();
    runZonedGuarded(() {
      () async* {
        yield 1;
        throw StateError('in $zone');
      }()
          .listen((e) => log.add('got $e'), onDone: done.complete);
    }, (e, _) => log.add('zone error: $e'), zoneValues: {#name: 'guarded'});
    await done.future;
    await turns();
  });
}
