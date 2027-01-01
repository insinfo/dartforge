// The entries of an `Expando` and the target of a `WeakReference` go in a message when
// something else of it reaches the key or the target.
import 'dart:isolate';

enum Color { red, green }

class Key {
  Key(this.id);
  final int id;
  Object? other;
}

class C {
  const C(this.x);
  final int x;
}

void top() {}

String read(Object? Function() f) {
  try {
    final v = f();
    return v is Key ? 'Key ${v.id}' : '$v';
  } catch (e) {
    return '$e'.split('\n').first;
  }
}

Future<List<T>> copies<T>(T value) async {
  final port = ReceivePort();
  port.sendPort.send(value);
  return [await port.first as T, await Isolate.run(() => value)];
}

Future<void> main() async {
  // The key goes in the message, also when only the value of another entry reaches it.
  final keys = [for (var i = 0; i < 200; i++) Key(i)];
  final numbers = Expando<Object>('numbers');
  for (final k in keys) {
    numbers[k] = k.id + 1 < keys.length ? keys[k.id + 1] : 'end';
  }
  for (final (Expando<Object> e, Key first) in await copies((numbers, keys.first))) {
    Object? at = first;
    var steps = 0;
    while (at is Key) {
      at = e[at];
      steps++;
    }
    print('chain $steps $at $e');
    e[first] = 1;
    final more = Key(-1);
    e[more] = 2;
    print('${e[first]} ${e[more]}');
  }
  for (final e in await copies(numbers)) {
    print('no key ${read(() => e[keys.first])} ${read(() => e[keys.last])}');
  }

  // Keys that the isolates share.
  final shared = Expando<int>();
  shared[Color.red] = 1;
  shared[const C(1)] = 2;
  shared[top] = 3;
  shared[#a] = 4;
  shared[const [1]] = 5;
  for (final e in await copies(shared)) {
    print('shared ${[e[Color.red], e[const C(1)], e[top], e[#a], e[const [1]]]}');
  }
  for (final (e, _, _) in await copies((shared, Color.red, const C(1)))) {
    print('shared with the keys ${[e[Color.red], e[const C(1)], e[top], e[#a], e[const [1]]]}');
  }

  // The value that holds its own key does not keep it.

  final cycle = Expando<Object>(), key = Key(7);
  cycle[key] = [key];
  for (final l in await copies([cycle, 1])) {
    print('cycle ${read(() => (l[0] as Expando)[key])}');
  }
  for (final l in await copies([cycle, key])) {
    print('cycle ${identical(((l[0] as Expando)[l[1]] as List)[0], l[1])}');
  }

  final removed = Expando<int>();
  for (final k in keys) {
    removed[k] = k.id;
  }
  for (final k in keys) {
    if (k.id % 3 > 0) removed[k] = null;
  }
  for (final l in await copies([removed, ...keys])) {
    print('removed ${[for (final k in l.skip(1)) ((l[0] as Expando)[k] as int?) ?? 0].fold(0, (int a, int b) => a + b)}');
  }

  final weak = [WeakReference(key), WeakReference(Color.green), WeakReference(const C(1)), WeakReference(top)];
  for (final l in await copies(weak)) {
    print('weak ${[for (final w in l) read(() => w.target)]}');
  }
  for (final l in await copies([...weak, key, Color.green, const C(1), top])) {
    print('weak ${[for (var i = 0; i < 4; i++) identical((l[i] as WeakReference).target, l[i + 4])]}');
  }
}
