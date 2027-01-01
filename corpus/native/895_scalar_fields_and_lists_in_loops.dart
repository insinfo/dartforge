// The writes of scalar fields do not touch the reference map of the object, and a
// `for-in` checks the class of the list once: both under collections, with lists of
// every storage and lists that change.
class Base {
  int a = 0;
  double d = 0;
  Object? r;
  late int once;
  late int computed = a + 1;
}

mixin Marked {
  bool mark = false;
  String name = 'none';
}

class Derived extends Base with Marked {
  int b;
  final List<int> own = [1, 2, 3];
  Derived(this.b);
}

class Box<T> {
  T value;
  int uses = 0;
  Box(this.value);
}

class Wide {
  int f0 = 0, f1 = 0, f2 = 0, f3 = 0, f4 = 0, f5 = 0, f6 = 0, f7 = 0, f8 = 0;
  int f9 = 0, f10 = 0, f11 = 0, f12 = 0, f13 = 0, f14 = 0, f15 = 0, f16 = 0;
  int f17 = 0, f18 = 0, f19 = 0, f20 = 0, f21 = 0, f22 = 0, f23 = 0, f24 = 0;
  int f25 = 0, f26 = 0, f27 = 0, f28 = 0, f29 = 0, f30 = 0, f31 = 0, f32 = 0;
  Object? r33;
  int f34 = 0;
}

class Version implements Comparable<Version> {
  final int n;
  Version(this.n);
  @override
  int compareTo(Version other) => n - other.n;
  @override
  String toString() => 'v$n';
}

@pragma('vm:never-inline')
int garbage(int n) {
  var total = 0;
  for (var i = 0; i < n; i++) {
    total += [i, '$i'].length;
  }
  return total;
}

void fields() {
  final all = [for (var i = 0; i < 2000; i++) Derived(i)];
  final wide = [for (var i = 0; i < 500; i++) Wide()];
  for (var turn = 0; turn < 6; turn++) {
    for (final o in all) {
      // Every pattern of the low bits, those of a reference included.
      o.a = o.b * 8 + turn;
      o.b += turn & 1;
      o.d = o.a / 3;
      o.mark = !o.mark;
      o.r = turn.isEven ? 'r${o.b}' : o;
      if (turn == 0) o.once = o.a + 2;
      (o as dynamic).b = o.b;
    }
    for (final w in wide) {
      w.f0 = 2 + turn * 8;
      w.f31 = 10;
      w.f32 = 18;
      w.f34 = 26;
      w.r33 = 'w$turn';
    }
    garbage(20000);
  }
  var a = 0, texts = 0, marks = 0;
  var d = 0.0;
  for (final o in all) {
    a += o.a + o.b + o.once + o.computed + o.own.length;
    d += o.d;
    if (identical(o.r, o)) texts++;
    if (o.mark) marks++;
  }
  print('$a ${d.toStringAsFixed(3)} $texts $marks ${all[7].name}');
  var s = 0;
  for (final w in wide) {
    s += w.f0 + w.f31 + w.f32 + w.f34 + '${w.r33}'.length;
  }
  print(s);
  final ints = Box<int>(10), names = Box<Object>('n');
  for (var i = 0; i < 1000; i++) {
    ints.value += 8;
    ints.uses++;
    names.value = i.isEven ? i : 'n$i';
    names.uses = ints.value;
  }
  garbage(20000);
  print('${ints.value} ${ints.uses} ${names.value} ${names.uses}');
}

int count<T>(List<T> list) {
  var n = 0;
  for (final x in list) {
    if (x != null) n++;
  }
  return n;
}

String join(List<Object?> list) {
  final b = StringBuffer();
  for (final x in list) {
    b.write('$x ');
  }
  return '$b';
}

num largest(List<Comparable<num>> list) {
  num best = -1;
  for (final x in list) {
    if (x.compareTo(best) > 0) best = x as num;
  }
  return best;
}

int versions(List<Version> list) {
  var n = 0;
  for (final v in list) {
    n = n * 10 + v.n;
  }
  for (var i = 0; i < list.length; i++) {
    n += list[i].n;
  }
  return n;
}

void lists() {
  print('${count([1, 2])} ${count([1.5])} ${count([true, false, true])} ${count(['a'])}');
  print(join([1, 2]) + join([0.5]) + join([true]) + join(['a', null, 3]) + join(<int>[]));
  print('${largest(<int>[3, 9, 4])} ${largest(<double>[2.5, 1])} ${largest(<num>[1, 2.5])}');
  final v = [for (var i = 1; i < 5; i++) Version(i)];
  print('${versions(v)} ${versions(List.of(v, growable: false))} ${versions(List.unmodifiable(v))}');
  print('${versions(<Never>[])} ${versions(const [])} ${versions(List<Version>.filled(2, v[2]))}');
  print(versions(v.reversed.toList()));
  print(versions(v.sublist(1)..add(Version(9))));
  // A list that changes under the loop.
  final growing = [...v];
  try {
    for (final x in growing) {
      if (x.n == 2) growing.add(x);
    }
  } on ConcurrentModificationError catch (e) {
    print('$e');
  }
  final replaced = [...v];
  var seen = '';
  for (final x in replaced) {
    seen += '$x';
    if (x.n == 1) {
      // The storage is another one, with the same length.
      for (var i = 0; i < 100; i++) {
        replaced.add(Version(i));
      }
      replaced.length = 4;
      replaced[1] = Version(7);
    }
  }
  print(seen);
  final nullable = <Version?>[v[0], null, v[1]];
  var nulls = 0;
  for (final x in nullable) {
    if (x == null) nulls++;
  }
  print(nulls);
}

String text(List<Object?> list, void Function(int) change) {
  final b = StringBuffer();
  var turn = 0;
  for (final x in list) {
    b.write('$x ');
    change(turn++);
  }
  return '$b';
}

String integers(List<int> list, void Function(int) change) {
  var s = 0, turn = 0;
  for (final x in list) {
    s = s * 10 + x;
    change(turn++);
  }
  return '$s';
}

String error(String Function() run) {
  try {
    return run();
  } catch (e) {
    return '$e';
  }
}

// The body changes the elements, and the storage under them, by a call it does not know.
void changed() {
  final mixed = <Object?>[1, 2, 3, 4, 5];
  final changes = <void Function(int)>[
    (i) => mixed[i == 0 ? 1 : 0] = null,
    (i) => mixed[(i + 1) % 5] = i.isEven ? 'o$i' : Version(i),
    (i) => mixed[(i + 1) % 5] = i + 0.5,
    (i) {
      garbage(200);
      mixed.length = 0;
      mixed.addAll([i, null, 'x', i * 1.5, Version(i)]);
    },
    (i) {
      if (i == 2) mixed.add(i);
    },
    (i) {
      if (i == 1) mixed.removeLast();
    },
  ];
  for (final change in changes) {
    print(error(() => text(mixed, change)));
  }
  final ints = [1, 2, 3, 4];
  // Views of the same list with a wider element type.
  final List<Object?> wide = ints;
  final List<num> numbers = ints;
  print(error(() => text(wide, (i) => ints[(i + 1) % 4] = i + 10)));
  print(error(() => text(wide, (i) => wide[0] = i == 2 ? null : i)));
  print(error(() => text(numbers, (i) => numbers[1] = 0.5)));
  print(error(() => integers(ints, (i) => ints[3] = 7)));
  print(error(() => integers(ints, (i) {
        garbage(200);
        ints
          ..length = 0
          ..addAll([i, i + 1, i + 2, i + 3]);
      })));
  print(error(() => integers(ints, (i) => ints.add(i))));
  print(error(() => integers(ints, (i) => ints.length = 1)));
  print(error(() => integers(List.filled(3, 5), (i) => garbage(200))));
}

void main() {
  fields();
  lists();
  changed();
}
