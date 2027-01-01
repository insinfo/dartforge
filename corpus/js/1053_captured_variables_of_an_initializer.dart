// A variable declared inside the initializer of a field, a global or a `late`
// local, captured by a closure and written. dart2js refuses it or loses the variable
// (UP146); the VM and dartdevc are right, and every mode follows them.
Object input() => (2, 20);

String observe(int Function() read, int value) => '${read()} $value';

int twice(void Function() change) {
  change();
  change();
  return 0;
}

final List<Object> top = [
  for (var i = 0; i < 6; i++) observe(() => i, i += 2),
];

final List<Object> condition = [
  if (input() case (2, int n)) observe(() => n, n = 7),
];

final Set<Object> changed = {
  for (var i = 0; i < 6; i++) ...[twice(() => i++), i],
};

final Map<Object, Object> mapped = {
  for (var i = 0; i < 4; i++) i: observe(() => i, ++i),
};

final List<Object> each = [
  for (var x in [1, 2]) observe(() => x, x *= 10),
];

final List<Object> record = [
  for (var (a, b) = (0, 5); a < 2; a++) observe(() => a + b, b -= 1),
];

/// Called after the loop: each iteration has its own variable.
final List<int Function()> later = [
  for (var i = 0; i < 3; i++) () => i += 10,
];

/// The two sides of `||` declare one variable, which the closure shares.
final (int Function(), Object) alternatives = switch (input()) {
  (1, int x) || (2, int x) => (() => x, (x, _) = (42, 0)),
  _ => throw StateError('unexpected'),
};

class Box {
  static final List<Object> still = [
    for (var i = 0; i < 2; i++) observe(() => i, i += 3),
  ];

  final List<Object> plain = [
    for (var i = 0; i < 2; i++) observe(() => i, i += 4),
  ];

  late final List<Object> lazy = [
    for (var i = 0; i < 2; i++) observe(() => i, i += 5),
  ];

  final List<Object> listed;

  Box() : listed = [for (var i = 0; i < 2; i++) observe(() => i, i += 6)];

  Box.named([int seed = 0]) : this();

  Box.body() : listed = [] {
    listed.add(plain.length);
  }
}

class Implicit {
  final List<Object> plain = [
    for (var i = 0; i < 2; i++) observe(() => i, i += 7),
  ];
}

mixin Mixed {
  final List<Object> mixed = [
    for (var i = 0; i < 2; i++) observe(() => i, i += 8),
  ];
}

class Applied with Mixed {}

extension type Wrapped(int v) {
  static final List<Object> all = [
    for (var i = 0; i < 2; i++) observe(() => i, i += 9),
  ];
}

void main() {
  print(top);
  print(condition);
  print(changed);
  print(mapped);
  print(each);
  print(record);
  print([for (final f in later) f()]);
  print([for (final f in later) f()]);
  print(Box.still);
  final b = Box();
  print([b.plain, b.lazy, b.listed, Box.named().plain, Box.body().plain]);
  print([Implicit().plain, Applied().mixed, Wrapped.all]);
  late final List<Object> local = [
    for (var i = 0; i < 2; i++) observe(() => i, i += 10),
  ];
  final force = () => local;
  print(force());
  late final List<Object> direct = [
    for (var i = 0; i < 2; i++) observe(() => i, i += 11),
  ];
  print(direct);
  print(alternatives.$1());
  late final int either = switch (input()) {
    (1, int x) || (2, int x) => (() {
        (x, _) = (x + 1, 0);
        return x;
      })(),
    _ => 0,
  };
  print((() => either)());
}
