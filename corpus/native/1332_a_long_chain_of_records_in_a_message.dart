// A message to another isolate may have a long chain of records, or one that has the same
// record in many places, with or without names; so may an argument that is checked.
import 'dart:isolate';

Object? chain(int n) {
  Object? l;
  for (var i = 0; i < n; i++) {
    l = (i, l);
  }
  return l;
}

Object? named(int n) {
  Object? l;
  for (var i = 0; i < n; i++) {
    l = (head: i, tail: l);
  }
  return l;
}

Object shared(int n) {
  Object r = (x: 1, y: 'a');
  for (var i = 0; i < n; i++) {
    r = (x: r, y: r);
  }
  return r;
}

int length(Object? l) {
  var n = 0;
  while (true) {
    switch (l) {
      case (_, final next) || (head: _, tail: final next):
        n++;
        l = next;
      case (x: final next, y: _):
        n++;
        l = next;
      default:
        return n;
    }
  }
}

void child((SendPort, Object?) message) =>
    message.$1.send((length(message.$2), message.$2));

Future<void> main() async {
  for (final Object? o in [chain(100000), named(100000), shared(60)]) {
    final port = ReceivePort();
    await Isolate.spawn(child, (port.sendPort, o));
    final (n, back) = await port.first as (int, Object?);
    final records = <Record>[], pairs = <(int, Object?)>[];
    (records as dynamic).add(o);
    if (o is (int, Object?)) (pairs as dynamic).add(o);
    print('$n ${length(back)} ${await Isolate.run(() => length(o))} '
        '${records.length} ${pairs.length}');
  }
}
