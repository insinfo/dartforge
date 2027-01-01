// A `const` declared in the header of a `for`, also of one inside a list, a set
// or a map, is a constant where it is read.
import 'dart:typed_data';

const k = 7;

enum Side { left, right }

class Pair {
  const Pair(this.a, this.b);
  final Object? a, b;
  @override
  String toString() => '($a, $b)';
}

List<Object> shadowed() {
  var i = 0;
  return [
    for (const k = 1; i < 3; i++) switch (i) { k => 'in', _ => '-' },
    switch (i) { k => 'out', _ => '-' },
  ];
}

Map<Object?, Object?> created() {
  var i = 0;
  return {
    for (const a = 'x'; i < 1; i++) ...{
      a: const [a, a],
      'pair': const Pair(a, a),
      'map': const <String, int>{a: 1},
    },
    if (i == 1)
      for (const b = Side.right; i < 2; i++) b: const Pair(b, k)
    else
      'none': null,
  };
}

Set<int> nested() {
  var i = 0;
  return {
    for (const a = 1; i < 1; i++)
      for (const b = a + 1; i < 1; i++)
        if (i < 0)
          -1
        else
          for (const d = b * 2; i < 1; i++) switch (4) { d => b, _ => 0 },
  };
}

List<String> enums(Side side) {
  var i = 0;
  return [
    for (const l = Side.left; i < 1; i++)
      switch (side) { l => 'left', Side.right => 'right' },
  ];
}

Iterable<int> lazily() sync* {
  var i = 0;
  yield* [
    for (const k = 1; i < 3; i++)
      if (i case k) i,
  ];
}

/// The constant is one object, which nobody changes.
void canonical() {
  for (const a = [1];;) {
    print(identical(a, const [1]));
    try {
      a.add(2);
      print('changed: $a');
    } on UnsupportedError {
      print('frozen');
    }
    break;
  }
  for (const p = Pair(1, k);;) {
    print(identical(p, const Pair(1, 7)));
    break;
  }
  var i = 0;
  print([
    for (const a = [1]; i < 1; i++) identical(a, const [1]),
    for (const a = {1}; i < 2; i++) identical(a, const {1}),
    for (const a = {'x': Pair(2, null)}; i < 3; i++)
      identical(a['x'], const Pair(2, null)),
  ]);
}

/// What only a constant expression may say.
void environment() {
  for (const b = bool.fromEnvironment('dartforge.none');;) {
    print(b);
    break;
  }
  var i = 0;
  print([
    for (const s = String.fromEnvironment('dartforge.none', defaultValue: 'z');
        i < 1;
        i++)
      s,
  ]);
}

/// The default value of a function inside the loop.
void defaults() {
  var i = 0;
  print([
    for (const a = 1; i < 1; i++)
      () {
        int g([int x = a]) => x;
        return g();
      }(),
  ]);
  for (const a = 3; i < 2; i++) {
    int g({int x = a + 1}) => x;
    print([g(), g(x: a)]);
  }
}

// A variable of the header that is a vector.
double lanes() {
  for (var v = Float32x4.splat(0.5), i = 0;; i++) {
    if (i == 3) return v.x + 0.5;
    v += v;
  }
}

List<double> laneList() => [
      for (var v = Float32x4.splat(0.5), i = 0; i < 2; i++, v += v) v.y + 0.25,
    ];

void main() {
  print(shadowed());
  print(created());
  print(nested());
  print([enums(Side.left), enums(Side.right)]);
  print(lazily().toList());
  var i = 0;
  final functions = [
    for (const c = Pair(k, null); i < 2; i++)
      () => identical(c, const Pair(7, null)),
  ];
  print([for (final f in functions) f()]);
  for (const k = 2; i < 4; i++) {
    const l = k + 1;
    print(switch (i) { k => 'k', l => 'l', _ => '-' });
  }
  canonical();
  environment();
  defaults();
  print([lanes(), ...laneList()]);
}
