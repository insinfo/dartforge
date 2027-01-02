// The result of an async function or of a stream cannot be delivered, because the zone of the
// program throws: the error goes to the caller, as any other.
import 'dart:async';

int calls = 0;
bool no = false;

// Most have an await that is not reached.
Future<int> value() async {
  print('body ${++calls}');
  try {
    if (no) await null;
    return 1;
  } catch (e) {
    print('inner $e');
    return 2;
  }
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

Future<int> plain() async {
  print('body ${++calls}');
  if (no) await null;
  throw 'body';
}

Future<int> end() async {
  print('body ${++calls}');
  if (no) await null;
  return 1;
}

Future<int> after() async {
  await null;
  print('body ${++calls}');
  return Future<int>.value(3);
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

// The error of a stream goes to the error callback of the zone first.
Stream<int> stream(int n) async* {
  print('body $n');
  if (n == 1) yield 1;
  throw 'body';
}

void listen(int n) {
  print('-- stream $n');
  runZonedGuarded(() {
    stream(n).listen((v) => print('value $v'),
        onError: (Object e) => print('error $e'), onDone: () => print('done'));
  }, (e, _) => print('zone $e'),
      zoneSpecification: ZoneSpecification(errorCallback: (self, parent, zone, e, s) {
        print('callback $e');
        throw 'callback';
      }));
}

Future<void> main() async {
  final all = {
    'value': value,
    'finally': withFinally,
    'error': error,
    'plain': plain,
    'end': end,
    'after': after,
  };
  for (final MapEntry(:key, value: f) in all.entries) {
    for (var refused = 0; refused < 3; refused++) {
      check('$key $refused', f, refused);
      await Future<void>.delayed(const Duration(milliseconds: 5));
    }
  }
  for (var n = 0; n < 2; n++) {
    listen(n);
    await Future<void>.delayed(const Duration(milliseconds: 5));
  }
  print('end');
}
