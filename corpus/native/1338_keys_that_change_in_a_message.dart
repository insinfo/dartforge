// vm-wrong: a key that asks a table that comes after its own in the message: the VM 3.6.2 and 3.14.5 read that one before it is ready, and throw (UP127)
// The tables of a message are indexed again where it arrives: keys that became equal
// are one, the first with the last value, and a key can ask any table of the message (N231).
import 'dart:isolate';

class Plain {}

/// Its hash code is in another table of the message.
class Asks {
  Asks(this.table, this.key);

  final Map<Object, int> table;
  final Object key;

  @override
  int get hashCode => table[key] ?? -5;

  @override
  bool operator ==(Object other) => other is Asks && identical(other.key, key);
}

/// Keys that are all equal once the message is on its way.
class Merging {
  Merging(this.n);

  static bool equal = false;

  final int n;

  @override
  int get hashCode => 7;

  @override
  bool operator ==(Object other) => identical(this, other) || equal && other is Merging && (other.n - n).isEven;
}

Future<Object?> received(Object? message, [void Function()? sent]) async {
  final port = ReceivePort();
  port.sendPort.send(message);
  sent?.call();
  return await port.first;
}

Future<void> main() async {
  final map = {for (var i = 0; i < 7; i++) Merging(i): i}..remove(Merging(2));
  final set = {for (var i = 0; i < 7; i++) Merging(i)};
  final gone = map.keys.elementAt(1);
  map.remove(gone);
  final merged = await received([map, set], () => Merging.equal = true) as List;
  final m = merged[0] as Map<Merging, int>, s = merged[1] as Set<Merging>;
  print([m.length, for (final MapEntry(:key, :value) in m.entries) '${key.n}: $value', m.containsKey(Merging(9)), m[Merging(8)]]);
  print([s.length, for (final key in s) key.n, s.contains(Merging(9)), s.lookup(Merging(8))?.n]);
  m[Merging(3)] = 30;
  s
    ..add(Merging(5))
    ..remove(Merging(4));
  print('${m.length} ${m.values.toList()} ${s.length} ${s.first.n}');
  for (final first in [true, false]) {
    final key = Plain();
    final table = {key: 7};
    final asks = Asks(table, key);
    final message = await received(first ? [table, {asks: 1}, {asks}, asks] : [{asks: 1}, {asks}, table, asks]) as List;
    final tables = first ? message.sublist(1) : message;
    print('${(tables[0] as Map)[message[3]]} ${(tables[1] as Set).contains(message[3])} ${message[3].hashCode}');
  }
}
