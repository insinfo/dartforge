// requer-dart: 3.10
// `const .new(…)` outside a constant context (N356): the keyword makes the argument a constant,
// also when the constructor is the primary one of an extension type, which is worth its argument.

extension type const E(List<int> values) {}
extension type const N.named(Map<String, int> values) {}
extension type const P<T>(T value) {}
extension type const Deep(List<Object> value) {
  const Deep.fixed(Object ignored) : this(const [1]);
}

class C {
  final int value;
  const C.new(this.value);
  const factory C.make(int v) = C;
}

mixin M {}

class D = C with M;

void main() {
  final E a = const .new([1]);
  final E b = const .new([1]);
  final N m = const .named({'a': 1});
  final N n = const .named({'a': 1});
  final P<double> half = const .new(7.5);
  final P<List<(int,)>> r = const .new([(1,)]);
  final P<List<(int,)>> s = const .new([(1,)]);
  final Deep deep = const .new([C(1), (2, [3])]);
  final Deep same = const .new([C(1), (2, [3])]);
  E fresh = .new([1]);
  E other = .new([1]);
  print(identical(a.values, b.values));
  print(identical(a.values, const E([1]).values));
  print(identical(m.values, n.values));
  print(identical(r.value, s.value));
  print(identical(deep.value, same.value));
  print(identical(fresh.values, other.values));
  print(half.value);

  for (final x in [a, fresh]) {
    try {
      x.values[0] = 9;
      print('mutable');
    } on UnsupportedError {
      print('immutable');
    }
  }
  try {
    m.values['b'] = 1;
    print('mutable');
  } on UnsupportedError {
    print('immutable');
  }

  final D first = const .new(1);
  final D second = const .new(1);
  final C made = const .make(4);
  final Deep fixed = const .fixed(4);
  print([identical(first, second), made.value, fixed.value]);
}
