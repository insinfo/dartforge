// A variable promoted to `Null`: what `?.` reads from it is a member of `Never`,
// which has the type `Never` and is never read.
class A {
  A? next;
  int k = 1;
  int f = 7;
  int operator [](int i) => i;
  int m() => 9;
}

String assigned(A? q) {
  if (q is! A) {
    q ??= q?.next?.next;
    return 'assigned $q';
  }
  return 'not';
}

String read(A? q) {
  if (q == null) {
    final x = q?.next;
    final int y = q?.next?.k ?? 3;
    final A? z = q?.next;
    final int h = q?.next?.hashCode ?? 4;
    return 'read $x $y $z $h';
  }
  return 'not';
}

String compound(A? q) {
  if (q is A) return 'not';
  int a = 1;
  a -= (q?.f ?? 8) % 5;
  int b = 1;
  b += q?.next?.k ?? 2;
  b += q?.m() ?? 2;
  b += q?[0] ?? 2;
  b += (q?.next)?.k ?? 2;
  q?.next?.next = A();
  return 'compound $a $b';
}

void main() {
  print(assigned(null));
  print(read(null));
  print(compound(null));
}
