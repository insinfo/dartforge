// The identity hash of an object that took the place of a dead one is another one,
// for every kind of body, and the hash of an object never changes while it lives,
// through collections.
import 'dart:async';
import 'dart:typed_data';

class Plain {
  int a = 1;
}

class Same {
  @override
  int get hashCode => super.hashCode + 1;
}

class Wide {
  Object? a, b, c, d, e, f, g, h;
}

enum Color { red, green }

class Counter {
  Counter(this.step);
  final int step;
  int add(int x) => x + step;
}

int repeated(int n, Object Function(int) make) {
  var equal = 0, last = -1;
  for (var i = 0; i < n; i++) {
    final h = identityHashCode(make(i));
    if (h == last) equal++;
    last = h;
  }
  return equal;
}

int different(int n, Object Function(int) make) =>
    {for (var i = 0; i < n; i++) identityHashCode(make(i))}.length;

void main() {
  final kinds = <String, Object Function(int)>{
    'object': (_) => Object(),
    'plain': (_) => Plain(),
    'wide': (_) => Wide(),
    'list': (i) => [i],
    'fixed': (i) => List<Object?>.filled(3, i),
    'bytes': (_) => Uint8List(8),
    'closure': (i) => () => i,
    'set': (i) => {i},
    'buffer': (_) => StringBuffer(),
    'map': (i) => {i: i},
    'future': (i) => Future<int>.value(i),
    'completer': (_) => Completer<int>(),
    'expando': (_) => Expando<int>(),
    'weak': (_) => WeakReference(Plain()),
    'finalizer': (_) => Finalizer<int>((_) {}),
    'iterator': (i) => [i].iterator,
    'tear-off': (i) => Counter(i).add,
  };
  final few = <String, Object Function(int)>{
    'large list': (i) => List<int>.filled(70000, i),
    'large bytes': (i) => Uint8List(600000),
    // Around the sizes where the count in the header saturates.
    for (final n in [65534, 65535, 65536]) ...{
      'list $n': (i) => List<Object?>.filled(n, i),
      'ints $n': (i) => List<int>.filled(n, i),
      'growable $n': (i) => List<int>.filled(n, i, growable: true),
      'bytes $n': (_) => Uint8List(n),
      'words $n': (_) => Int64List(n),
      'buffer $n': (_) => StringBuffer('x' * n),
    },
  };
  for (final e in kinds.entries) {
    print('${e.key}: ${repeated(3000, e.value) < 3} ${different(3000, e.value) > 2950}');
  }
  for (final e in few.entries) {
    print('${e.key}: ${repeated(20, e.value) < 2} ${different(20, e.value) > 17}');
  }
  print([Same().hashCode != Same().hashCode, Plain().hashCode != Plain().hashCode]);

  final kept = <Object>[
    for (var i = 0; i < 200; i++) ...[for (final make in kinds.values) make(i)],
    for (final make in few.values) make(1),
  ];
  final hashes = [for (final o in kept) identityHashCode(o)];
  final byIdentity = Set<Object>.identity()..addAll(kept);
  for (var i = 0; i < 30; i++) {
    different(1000, kinds['list']!);
  }
  var changed = 0;
  for (var i = 0; i < kept.length; i++) {
    if (identityHashCode(kept[i]) != hashes[i]) changed++;
  }
  print([changed, hashes.toSet().length > kept.length - 20]);
  print([byIdentity.length == kept.length, kept.every(byIdentity.contains)]);
  print(hashes.every((h) => h > 0 && h < 1 << 30));

  // Values with a hash of their own, the same wherever it is read.
  print([
    identityHashCode(Color.red) == Color.red.hashCode,
    Color.red.hashCode != Color.green.hashCode,
    identityHashCode(int) == identityHashCode(int),
    identityHashCode(#a) == identityHashCode(#a),
    identityHashCode(null) == null.hashCode,
    identityHashCode(1.5) == 1.5.hashCode,
    identityHashCode('ab') == 'ab'.hashCode,
  ]);

  // Objects whose hash was read, as keys of what goes by identity.
  final expando = Expando<int>();
  final weak = [for (final o in kept) WeakReference(o)];
  final finalizer = Finalizer<int>((_) {});
  for (var i = 0; i < kept.length; i++) {
    expando[kept[i]] = i;
    finalizer.attach(kept[i], i, detach: kept[i]);
  }
  different(3000, kinds['object']!);
  changed = 0;
  for (var i = 0; i < kept.length; i++) {
    if (expando[kept[i]] != i || !identical(weak[i].target, kept[i])) changed++;
    if (identityHashCode(kept[i]) != hashes[i]) changed++;
    finalizer.detach(kept[i]);
  }
  print(changed);

  // Two tear-offs of a method are equal by the receiver, and so is their hash.
  final counters = [for (var i = 0; i < 2000; i++) Counter(i)];
  final tears = {for (final c in counters) c.add};
  different(3000, kinds['tear-off']!);
  print([tears.length, counters.every((c) => tears.contains(c.add))]);
  print({for (final c in counters) c.add.hashCode}.length > 1990);
  final x = [1.5, 3.0 / counters[2].step, 1 << 62, (1 << 61) * counters[2].step];
  print([
    (x[0] as double).floor.hashCode == (x[1] as double).floor.hashCode,
    (x[2] as int).gcd.hashCode == (x[3] as int).gcd.hashCode,
    'ab'.contains.hashCode == ('a' + 'b').contains.hashCode,
    null.toString.hashCode == null.toString.hashCode,
    main.hashCode == main.hashCode,
  ]);
  int Function() make(int i) => () => i;
  final functions = [for (var i = 0; i < 2000; i++) make(i)];
  print({for (final f in functions) f.hashCode}.length > 1990);
}
