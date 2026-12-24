// A `final` variable every alternative of a `||` pattern declares is assigned
// in the body, however many alternatives there are and however they nest.
sealed class Box {}

class A extends Box {
  final List<int> c;
  A(this.c);
}

class B extends Box {
  final List<int> c;
  B(this.c);
}

class C extends Box {
  final List<int> c;
  C(this.c);
}

class D extends Box {
  final int? n;
  D(this.n);
}

List<int> left(Box b) => switch (b) {
      A(:final c) || B(:final c) || C(:final c) => c,
      D() => const [],
    };

List<int> right(Box b) => switch (b) {
      A(:final c) || (B(:final c) || C(:final c)) => c,
      _ => const [],
    };

String pairs(Object? o) => switch (o) {
      (final int a, final int b) ||
      (final int a, _, final int b) ||
      [final int a, final int b] ||
      {'a': final int a, 'b': final int b} =>
        '${a + b}',
      _ => 'none',
    };

String guarded(Box b) {
  switch (b) {
    case A(:final c) || B(:final c) || C(:final c) when c.length > 1:
      final f = () => c.length;
      return 'many ${f()}';
    case A(:var c) || B(:var c) || C(:var c):
      c = [...c, 0];
      return 'few $c';
    case D(n: 4 && final n) || D(n: null && final int? n) || D(:final n):
      return 'd $n';
    default:
      return 'other';
  }
}

void main() {
  final boxes = [
    A([1]),
    B([2, 3]),
    C([]),
    D(null),
    D(4),
  ];
  for (final b in boxes) {
    print('${left(b)} ${right(b)} ${guarded(b)}');
    if (b case A(:final c) || B(:final c) || C(:final c)) print('if $c');
  }
  print([
    (1, 2),
    (1, 'x', 3),
    [4, 5],
    {'a': 6, 'b': 7},
    8,
  ].map(pairs).toList());
}
