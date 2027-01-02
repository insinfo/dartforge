// The zone of the program refuses what delivers the result of an async function or of a
// stream: the error goes to the caller, no handler of the function sees it, and the
// function ends.
import 'dart:async';

int calls = 0;
bool no = false;

// Most have an await, which the first round does not reach.
Future<int> value() async {
  print('body ${++calls}');
  if (no) await null;
  return 1;
}

Future<int> caught() async {
  print('body ${++calls}');
  try {
    if (no) await null;
    return 1;
  } catch (e) {
    print('inner $e');
    return 2;
  }
}

// The `try` has no await of its own.
Future<int> caughtInOneStep() async {
  print('body ${++calls}');
  if (no) await null;
  for (var i = 0; i < 2; i++) {
    try {
      if (i == 1) return i;
    } catch (e) {
      print('inner $e');
      return 2;
    }
  }
  return 3;
}

Future<int> withFinally() async {
  print('body ${++calls}');
  try {
    if (no) await null;
    return 1;
  } catch (e) {
    print('inner $e');
    return 2;
  } finally {
    print('finally');
  }
}

Future<int> error() async {
  print('body ${++calls}');
  try {
    if (no) await null;
    throw 'body';
  } catch (e) {
    print('inner $e');
    rethrow;
  }
}

Future<int> plainError() async {
  print('body ${++calls}');
  if (no) await null;
  throw 'body';
}

Future<int> errorWithoutAwait() async {
  print('body ${++calls}');
  throw 'body';
}

void check(String name, Future<Object?> Function() body, int refused) {
  print('-- $name');
  runZonedGuarded(() {
    try {
      body().then((v) => print('value $v'),
          onError: (Object e) => print('error $e'));
      print('returned');
    } catch (e) {
      print('caught $e');
    }
  }, (e, _) => print('zone $e'),
      zoneSpecification: ZoneSpecification(
          scheduleMicrotask: (self, parent, zone, action) {
        if (refused-- > 0) throw 'schedule';
        parent.scheduleMicrotask(zone, action);
      }));
}

// The end of a stream that the zone refuses: an error, which the targets give to
// different places, and no second try.
Stream<int> ended() async* {
  ends++;
}

int ends = 0;

void listenToTheEnd(int refused) {
  runZonedGuarded(() {
    ended().listen(null);
  }, (e, _) {},
      zoneSpecification: ZoneSpecification(
          scheduleMicrotask: (self, parent, zone, action) {
        if (ends > 0 && refused-- > 0) throw 'schedule';
        parent.scheduleMicrotask(zone, action);
      }));
}

// The error of a stream goes to the error callback of the zone first.
Stream<int> stream(int n) async* {
  print('body $n');
  if (n == 1) yield 1;
  throw 'body';
}

void listen(int n, int refused) {
  print('-- stream $n $refused');
  runZonedGuarded(() {
    stream(n).listen((v) => print('value $v'),
        onError: (Object e) => print('error $e'), onDone: () => print('done'));
  }, (e, _) => print('zone $e'),
      zoneSpecification: ZoneSpecification(errorCallback: (self, parent, zone, e, s) {
        print('callback $e');
        if (refused-- > 0) throw 'callback';
        return null;
      }));
}

Future<void> main() async {
  final all = {
    'value': value,
    'caught': caught,
    'caught in one step': caughtInOneStep,
    'finally': withFinally,
    'error': error,
    'plain error': plainError,
    'error without await': errorWithoutAwait,
  };
  for (no in [false, true]) {
    for (final MapEntry(:key, value: f) in all.entries) {
      // Refused after the function goes on, an error has other ways on each target.
      for (var refused = 0; refused < (no ? 1 : 3); refused++) {
        check('$key $refused', f, refused);
        await Future<void>.delayed(const Duration(milliseconds: 5));
      }
    }
  }
  for (var refused = 0; refused < 3; refused++) {
    ends = 0;
    listenToTheEnd(refused);
    await Future<void>.delayed(const Duration(milliseconds: 5));
    print('ended $ends');
  }
  for (var n = 0; n < 2; n++) {
    for (var refused = 0; refused < 3; refused++) {
      listen(n, refused);
      await Future<void>.delayed(const Duration(milliseconds: 5));
    }
  }
  print('end');
}
